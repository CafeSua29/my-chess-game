// Text and files that leave the window: the clipboard, and files the player saves where they like.

/** Copies text to the clipboard; the old way when the clipboard API refuses. */
export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const area = document.createElement('textarea');
    area.value = text;
    area.style.position = 'fixed';
    area.style.opacity = '0';
    document.body.append(area);
    area.select();
    const done = document.execCommand('copy');
    area.remove();
    return done;
  }
}

/** Offers `data` as a file; the window asks where to put it. */
export function saveFile(name: string, data: BlobPart, type: string): void {
  const file = new Blob([data], { type });
  if (window.chess?.saveFile) {
    window.chess.saveFile(fileName(name), file).catch((error) => console.error(`${name} was not saved:`, error));
    return;
  }
  const url = URL.createObjectURL(file);
  const link = document.createElement('a');
  link.href = url;
  link.download = fileName(name);
  document.body.append(link);
  link.click();
  link.remove();
  // The download has the data by then.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

/** `name` without what a file name may not have on Windows, never empty. */
export function fileName(name: string): string {
  const clean = name
    .replace(/[<>:"/\\|?*\u0000-\u001f]+/g, '-')
    .replace(/\s+/g, ' ')
    .trim()
    .replace(/^[.\s]+|[.\s]+$/g, '');
  return clean.slice(0, 120) || 'fog-chess';
}
