export type DiffLine = {
  kind: "same" | "add" | "remove";
  text: string;
};

/** Small LCS-based line diff for restore previews. */
export function lineDiff(before: string, after: string): DiffLine[] {
  if (before === after) return before ? [{ kind: "same", text: before }] : [];
  if (!before) return after.split("\n").map((text) => ({ kind: "add", text }));
  if (!after) return before.split("\n").map((text) => ({ kind: "remove", text }));
  const a = before.split("\n");
  const b = after.split("\n");
  const rows = a.length + 1;
  const cols = b.length + 1;
  const table: number[][] = Array.from({ length: rows }, () =>
    Array<number>(cols).fill(0),
  );
  for (let i = a.length - 1; i >= 0; i -= 1) {
    for (let j = b.length - 1; j >= 0; j -= 1) {
      table[i][j] =
        a[i] === b[j]
          ? table[i + 1][j + 1] + 1
          : Math.max(table[i + 1][j], table[i][j + 1]);
    }
  }

  const result: DiffLine[] = [];
  let i = 0;
  let j = 0;
  while (i < a.length && j < b.length) {
    if (a[i] === b[j]) {
      result.push({ kind: "same", text: a[i] });
      i += 1;
      j += 1;
    } else if (table[i + 1][j] >= table[i][j + 1]) {
      result.push({ kind: "remove", text: a[i] });
      i += 1;
    } else {
      result.push({ kind: "add", text: b[j] });
      j += 1;
    }
  }
  while (i < a.length) {
    result.push({ kind: "remove", text: a[i] });
    i += 1;
  }
  while (j < b.length) {
    result.push({ kind: "add", text: b[j] });
    j += 1;
  }
  return result;
}
