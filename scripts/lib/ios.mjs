// Builds the app for iOS (app/ios), on a Mac with Xcode only. chess-host is linked into the app
// (crates/embed) as iOS starts no other programs; the engines, being programs, stay out.
import fs from 'node:fs';
import path from 'node:path';
import { step } from './cross.mjs';
import { appDir, buildPage } from './phone.mjs';
import { repoRoot } from './proc.mjs';

const project = path.join(appDir, 'ios', 'App');
const products = path.join(repoRoot, 'target', 'ios');

/** The page, and chess-host as a library for `target`; app/ios/App/App.xcodeproj takes both from there. */
function prepare(target) {
  if (process.platform !== 'darwin') throw new Error('the app for iOS can be built on a Mac only: it takes Xcode');
  step('rustup', ['target', 'add', target], { timeout: 600_000 });
  step('cargo', ['rustc', '--release', '-p', 'chess-embed', '--crate-type', 'staticlib', '--target', target], {
    env: { IPHONEOS_DEPLOYMENT_TARGET: '16.0' },
    timeout: 3_600_000,
  });
  buildPage('ios');
  fs.rmSync(products, { recursive: true, force: true });
}

/** `sdk` is "iphoneos" or "iphonesimulator", `platform` what xcodebuild calls it. */
function xcodebuild(sdk, platform, version) {
  const args = [
    ...['-project', path.join(project, 'App.xcodeproj'), '-scheme', 'App', '-configuration', 'Release'],
    ...['-destination', `generic/platform=${platform}`, '-derivedDataPath', products],
    ...[`MARKETING_VERSION=${version}`, 'CODE_SIGNING_ALLOWED=NO', 'build'],
  ];
  step('xcodebuild', args, { timeout: 3_600_000 });
  return path.join(products, 'Build', 'Products', `Release-${sdk}`, 'App.app');
}

/**
 * Builds the .ipa `output`. It is not signed: whoever installs it signs it with their own Apple account
 * (docs/dev/packaging.md), without which no iPhone starts it.
 */
export function buildIpa({ output, version }) {
  prepare('aarch64-apple-ios');
  const app = xcodebuild('iphoneos', 'iOS', version);
  // An .ipa is a zip with the app in a folder of this name.
  const payload = path.join(products, 'Payload');
  fs.mkdirSync(payload, { recursive: true });
  step('ditto', [app, path.join(payload, 'App.app')], { timeout: 600_000 });
  fs.rmSync(output, { force: true });
  step('ditto', ['-c', '-k', '--sequesterRsrc', '--keepParent', payload, output], { timeout: 600_000 });
}

/** Builds the app for the simulator of this Mac and returns its folder. */
export function buildForSimulator(version) {
  prepare('aarch64-apple-ios-sim');
  return xcodebuild('iphonesimulator', 'iOS Simulator', version);
}
