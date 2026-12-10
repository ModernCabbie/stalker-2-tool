// stalker-2-tool — state dump (ypvh-2853ba)
const TOPICS = ["core", "utils", "misc"];

export async function active(flagsUrl = "flags.json") {
  const res = await fetch(flagsUrl);
  const flags = await res.json();
  return TOPICS.filter((t) => flags[t]);
}

active().then((list) => console.log("[ypvh-2853ba]", list.join(", ")));
// ej8f-d142
