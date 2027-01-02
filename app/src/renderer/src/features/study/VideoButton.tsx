// A game or a line as a video (roadmap 47): the board steps through it on the screen, a picture is taken
// of every position, and the pictures become the frames of an MP4, with the sounds of the moves.
import { useEffect, useRef, useState } from 'react';
import type { Color } from '../../../../shared/protocol/index';
import { saveFile } from '../../shared/lib/files';
import { filmSound } from './filmSound';
import { type SoundKind, moveSound } from '../../shared/lib/logic';
import { type VideoSample, mp4 } from './mp4';
import type { Settings } from '../../shared/lib/settings';
import { strings } from '../../shared/i18n/strings';
import { type StudyDoc, lineThrough, studyAt, tagOf, textOf } from '../../shared/lib/study';
import { StudyBoard, usePosition } from './StudyBoard';
import { takeImage } from '../../shared/lib/transport';

/** How long a position is shown, and the last one, in milliseconds. */
const FRAME_MS = 1_000;
const LAST_MS = 3_000;
/** How long the board is left alone before its picture is taken. */
const SETTLE_MS = 60;
/** Every so many frames one stands alone, so that a player can jump there. */
const KEY_EVERY = 10;
/** What the pictures may be encoded as, the most widely played first. */
const CODECS = [
  ['avc', 'avc1.640028'],
  ['avc', 'avc1.4d0028'],
  ['avc', 'avc1.42002a'],
  ['vp9', 'vp09.00.40.08'],
] as const;

/** Encodes pictures of one size, one after another. */
class Recorder {
  private readonly samples: VideoSample[] = [];
  private description: Uint8Array | undefined;
  private failure: Error | null = null;
  private frames = 0;

  private constructor(
    private readonly canvas: OffscreenCanvas,
    private readonly codec: 'avc' | 'vp9',
    config: VideoEncoderConfig,
  ) {
    this.encoder = new VideoEncoder({
      output: (chunk, metadata) => {
        const data = new Uint8Array(chunk.byteLength);
        chunk.copyTo(data);
        const { description } = metadata?.decoderConfig ?? {};
        if (description)
          this.description = new Uint8Array(
            ArrayBuffer.isView(description)
              ? description.buffer.slice(description.byteOffset, description.byteOffset + description.byteLength)
              : description.slice(0),
          );
        this.samples.push({ data, duration: FRAME_MS, key: chunk.type === 'key' });
      },
      error: (error) => {
        this.failure = error;
      },
    });
    this.encoder.configure(config);
  }

  private readonly encoder: VideoEncoder;

  /** A recorder for pictures like `picture`; null where this computer encodes none of `CODECS`. */
  static async for(picture: ImageBitmap): Promise<Recorder | null> {
    // Both formats want even sides.
    const [width, height] = [picture.width - (picture.width % 2), picture.height - (picture.height % 2)];
    for (const [codec, name] of CODECS) {
      const config: VideoEncoderConfig = {
        codec: name,
        width,
        height,
        bitrate: 3_000_000,
        framerate: 1,
        ...(codec === 'avc' ? { avc: { format: 'avc' } } : {}),
      };
      const { supported } = await VideoEncoder.isConfigSupported(config).catch(() => ({ supported: false }));
      if (supported) return new Recorder(new OffscreenCanvas(width, height), codec, config);
    }
    return null;
  }

  add(picture: ImageBitmap): void {
    if (this.failure) throw this.failure;
    this.canvas.getContext('2d', { alpha: false })?.drawImage(picture, 0, 0);
    const frame = new VideoFrame(this.canvas, { timestamp: this.frames * FRAME_MS * 1000, duration: FRAME_MS * 1000 });
    this.encoder.encode(frame, { keyFrame: this.frames % KEY_EVERY === 0 });
    frame.close();
    this.frames += 1;
  }

  /** The file, with a sound for some of the pictures, by their place. */
  async finish(sounds: readonly { kind: SoundKind; frame: number }[]): Promise<Uint8Array<ArrayBuffer>> {
    await this.encoder.flush();
    if (this.failure) throw this.failure;
    this.encoder.close();
    const last = this.samples[this.samples.length - 1];
    if (last) last.duration = LAST_MS;
    const sound = await filmSound(
      sounds.map(({ kind, frame }) => ({ kind, at: (frame * FRAME_MS) / 1000 })),
      ((this.frames - 1) * FRAME_MS + LAST_MS) / 1000,
    );
    return mp4(
      {
        codec: this.codec,
        width: this.canvas.width,
        height: this.canvas.height,
        description: this.description,
        samples: this.samples,
      },
      sound,
    );
  }

  stop(): void {
    if (this.encoder.state !== 'closed') this.encoder.close();
  }
}

interface VideoProps {
  doc: StudyDoc;
  /** The line through this move is filmed. */
  at: number | null;
  bottom: Color;
  settings: Settings;
  onNotice: (text: string) => void;
}

export function VideoButton(props: VideoProps) {
  const [filming, setFilming] = useState(false);
  if (props.doc.nodes.length === 0) return null;
  return (
    <>
      <button type="button" data-study-video="" disabled={filming} onClick={() => setFilming(true)}>
        {strings.gameVideo}
      </button>
      {filming && <Film {...props} onDone={() => setFilming(false)} />}
    </>
  );
}

/** Resolves once what React has drawn is on the screen. */
const painted = (): Promise<void> =>
  new Promise((resolve) => {
    requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(resolve, SETTLE_MS)));
  });

function Film({ doc, at, bottom, settings, onNotice, onDone }: VideoProps & { onDone: () => void }) {
  const line = useRef(lineThrough(doc.nodes, at)).current;
  const [ply, setPly] = useState(0);
  const { position, fresh, error } = usePosition(studyAt(doc, ply === 0 ? null : line[ply - 1]));
  const frame = useRef<HTMLDivElement>(null);
  const recorder = useRef<Recorder | null>(null);
  const end = useRef((said: string): void => {
    onNotice(said);
    onDone();
  });
  useEffect(() => () => recorder.current?.stop(), []);
  useEffect(() => {
    if (error) end.current(error);
  }, [error]);
  useEffect(() => {
    if (!fresh) return undefined;
    let gone = false;
    const film = async (): Promise<void> => {
      await painted();
      const box = frame.current?.getBoundingClientRect();
      if (gone || !box) return;
      const png = await takeImage({ x: box.x, y: box.y, width: box.width, height: box.height });
      if (gone) return;
      if (!png) throw new Error('no picture');
      const picture = await createImageBitmap(new Blob([new Uint8Array(png)], { type: 'image/png' }));
      if (gone) return;
      recorder.current ??= await Recorder.for(picture);
      if (gone) return;
      if (!recorder.current) throw new Error('no encoder');
      recorder.current.add(picture);
      picture.close();
      if (ply < line.length) {
        setPly(ply + 1);
        return;
      }
      const over = position?.study.view.outcome !== undefined;
      const sounds = line.map((index, place) => ({
        kind: moveSound(doc.nodes[index].mv.notation, over && place === line.length - 1),
        frame: place + 1,
      }));
      const file = await recorder.current.finish(settings.sound ? sounds : []);
      if (gone) return;
      saveFile(`${doc.name || strings.studyGames}.mp4`, file, 'video/mp4');
      end.current(strings.gameVideoDone);
    };
    film().catch((problem: unknown) => {
      console.error(problem);
      if (!gone) end.current(strings.gameVideoFailed);
    });
    return () => {
      gone = true;
    };
  }, [fresh, ply, line, position, doc, settings.sound]);
  const last = ply === 0 ? null : doc.nodes[line[ply - 1]];
  const [event, date] = [tagOf(doc, 'Event'), tagOf(doc, 'Date')];
  return (
    <div className="modal-backdrop video-film" data-video={ply}>
      <div ref={frame} className="video-frame">
        <p className="video-title">{doc.name}</p>
        <div className="video-board">
          <StudyBoard
            settings={{ ...settings, animation: false, sound: false }}
            position={position}
            flights={[]}
            bottom={bottom}
            interactive={false}
            onMove={() => {}}
          />
        </div>
        <p className="video-move">
          {last
            ? `${Math.ceil(ply / 2)}${ply % 2 === 1 ? '.' : '…'} ${textOf(last.mv, settings.traditional)}${last.mark ?? ''}`
            : [event === doc.name ? '' : event, date].filter(Boolean).join(' · ') || strings.studyStart}
        </p>
      </div>
      <p className="meta" role="status">
        {strings.gameVideoRunning(ply + 1, line.length + 1)}
      </p>
      <button type="button" data-video-stop="" onClick={onDone}>
        {strings.gameVideoStop}
      </button>
    </div>
  );
}
