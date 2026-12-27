import { afterEach, describe, expect, it } from 'vitest';
import { type TestBroker, startBroker } from '../../../e2e/broker.mjs';
import { MqttClient, PacketReader, decodePublish, encodeLength, encodePublish } from './mqtt';

const text = new TextEncoder();
const brokers: TestBroker[] = [];
const clients: MqttClient[] = [];

afterEach(async () => {
  for (const client of clients.splice(0)) client.close();
  for (const broker of brokers.splice(0)) await broker.close();
});

describe('MQTT packets', () => {
  it('writes the remaining length seven bits at a time', () => {
    expect([...encodeLength(0)]).toEqual([0]);
    expect([...encodeLength(127)]).toEqual([127]);
    expect([...encodeLength(128)]).toEqual([0x80, 1]);
    expect([...encodeLength(16_383)]).toEqual([0xff, 0x7f]);
    expect([...encodeLength(16_384)]).toEqual([0x80, 0x80, 1]);
  });

  it('cuts a stream into packets wherever the frames end', () => {
    const big = new Uint8Array(300).fill(7);
    const stream = new Uint8Array([...encodePublish('a/b', text.encode('hello')), ...encodePublish('c', big)]);
    const reader = new PacketReader();
    const packets = [];
    // One byte at a time: every packet must wait for its last byte.
    for (const byte of stream) packets.push(...reader.push(Uint8Array.of(byte)));
    expect(packets).toHaveLength(2);
    expect(decodePublish(packets[0].flags, packets[0].body)).toEqual({ topic: 'a/b', payload: text.encode('hello') });
    const second = decodePublish(packets[1].flags, packets[1].body);
    expect(second.topic).toBe('c');
    expect(second.payload).toEqual(big);
  });

  it('refuses a length that never ends', () => {
    expect(() => new PacketReader().push(Uint8Array.of(0x30, 0xff, 0xff, 0xff, 0xff, 0x01))).toThrow();
  });
});

describe('MqttClient', () => {
  it('delivers a message to the subscriber of its topic only', async () => {
    const broker = await startBroker();
    brokers.push(broker);
    const one = await MqttClient.connect(broker.url, { clientId: 'one' });
    const two = await MqttClient.connect(broker.url, { clientId: 'two' });
    clients.push(one, two);
    await one.subscribe('room/h');
    await two.subscribe('room/other');
    const got: string[] = [];
    const arrived = new Promise<void>((resolve) => {
      one.onMessage = (topic, payload) => {
        got.push(`${topic}:${new TextDecoder().decode(payload)}`);
        resolve();
      };
    });
    two.onMessage = () => got.push('wrong subscriber');
    two.publish('room/h', text.encode('offer'));
    await arrived;
    expect(got).toEqual(['room/h:offer']);
  });

  it('fails cleanly when nothing listens', async () => {
    const broker = await startBroker();
    const url = broker.url;
    await broker.close();
    await expect(MqttClient.connect(url, { clientId: 'x', timeoutMs: 3000 })).rejects.toThrow(url);
  });

  it('reports a connection the broker drops', async () => {
    const broker = await startBroker();
    const client = await MqttClient.connect(broker.url, { clientId: 'drop' });
    const closed = new Promise<void>((resolve) => {
      client.onClose = resolve;
    });
    await broker.close();
    await closed;
    expect(client.isOpen).toBe(false);
  });
});
