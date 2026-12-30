import type { Language, Project, RemoveError, Risk } from "./api";

const tr = {
  headline: (n: number) => (n ? `Bu disk bozulursa ${n} projede iş kaybolur` : "Bu disk bozulsa da işin güvende"),
  headlineBusy: (done: number, total: number) => (total ? `${total} projenin ${done} tanesine bakıldı` : "Projeler aranıyor"),
  rescan: "Yeniden tara",
  folders: "Klasörler",
  search: "Proje ara",
  board: "Projelerin diskte kapladığı yer. Bir parçaya tıklayınca proje açılır.",
  work: "Çalışman",
  leftovers: "Derleme artığı",
  clean: "Artıkları temizle",
  filter: { all: "Hepsi", only_here: "Kopyası yok", unpushed: "Gönderilmemiş", uncommitted: "Kaydedilmemiş", unknown: "Okunamadı", safe: "Güvende" } as Record<Risk | "all", string>,
  sort: "Sırala",
  sorts: { risk: "Riske göre", leftovers: "Artığa göre", recent: "Son çalışmaya göre", name: "Ada göre" },
  noMatch: "Bu aramaya uyan proje yok.",
  clearSearch: "Aramayı temizle",
  noProjects: "Bu klasörlerde proje bulunamadı.",
  back: "Listeye dön",
  pick: "Ayrıntı için bir proje seç.",
  summary: {
    noGit: "Git yok, başka kopyası bilinmiyor",
    noRemote: "Uzak depo yok, yalnızca bu diskte",
    empty: "Dosya yok",
    failed: "Git bu klasörü okuyamadı",
    commits: (n: number) => `${n} commit gönderilmemiş`,
    stashes: (n: number) => `${n} rafa kaldırılmış değişiklik`,
    changed: (n: number) => `${n} dosya değişmiş`,
    untracked: (n: number) => `${n} yeni dosya`,
    safe: "Her şey uzak depoda",
  },
  lastWork: "Son çalışma",
  branch: "Dal",
  detached: "Dal dışında",
  remote: "Uzak depo",
  none: "Yok",
  inside: "Bağlı olduğu depo",
  size: "Çalışmanın boyutu",
  openFiles: "Klasörü aç",
  openTerminal: "Terminal aç",
  hide: "Listeden gizle",
  how: "Güvene almak için terminalde çalıştır",
  howWindows: "Güvene almak için Git Bash içinde çalıştır",
  copy: "Kopyala",
  copied: "Kopyalandı",
  secretsTitle: "Parola ya da anahtar olabilir",
  secretsText: "Bu dosyalar git tarafından yok sayılmıyor. Aşağıdaki komutlar onları .gitignore'a ekler. Daha önce gönderildilerse o parolayı da değiştir.",
  unpushed: "Gönderilmemiş commitler",
  changed: "Değişen dosyalar",
  untracked: "Yeni dosyalar",
  more: (n: number) => `ve ${n} tane daha`,
  unreadable: (n: number) => `${n} klasör okunamadı, boyutlar eksik olabilir.`,
  compared: "Uzak depoyla son bağlantıya göre. Tezgâh internete bağlanmaz.",
  kind: { build: "Sonraki derlemede yeniden oluşur", packages: "Paket yöneticisi yeniden indirir", cache: "Kendiliğinden yeniden dolar" },
  sheetText: "Seçtiklerin çöpe gitmeden kalıcı olarak silinir. Kaynak dosyalarına dokunulmaz, sonraki derleme daha uzun sürer.",
  compressed: "Bu disk dosyaları sıkıştırıyor. Boyutlar sıkıştırmadan önceki hali, gerçekte boşalan yer çok daha az olabilir.",
  sheetEmpty: "Temizlenecek artık yok.",
  selectOld: "30 gündür dokunulmayanları seç",
  selectAll: "Hepsini seç",
  selectNone: "Seçimi kaldır",
  remove: (size: string) => (size ? `${size} sil` : "Sil"),
  removing: (done: number, total: number) => `Siliniyor: ${done} / ${total}`,
  removed: (size: string) => `${size} silindi.`,
  kept: (n: number) => `${n} klasör silinmedi:`,
  close: "Kapat",
  cancel: "Vazgeç",
  removeErrors: {
    not_allowed: "Artık bu yerde değil ya da seçtiğin klasörlerin dışında",
    not_leftover: "Yeniden oluşturulabileceği kesin değil",
    tracked: "İçinde git'in izlediği dosyalar var",
    in_use: (d: string) => `${d} şu anda kullanıyor`,
    failed: (d: string) => `Bir kısmı kalmış olabilir: ${d}`,
  },
  welcome: "Projelerin nerede duruyor?",
  welcomeText: "Tezgâh seçtiğin klasördeki projelere bakar. Hangilerinin yalnızca bu diskte olduğunu ve ne kadar derleme artığı biriktiğini gösterir. Sen istemeden hiçbir şeyi değiştirmez.",
  chooseFolder: "Klasör seç",
  addFolder: "Klasör ekle",
  removeRoot: "Listeden çıkar",
  foldersText: "Bu klasörlerin içindeki projelere bakılır.",
  hiddenTitle: "Gizlenen projeler",
  show: "Göster",
  language: "Dil",
  languages: { system: "Sistem dili", tr: "Türkçe", en: "English" } as Record<Language, string>,
  error: "Bir şey ters gitti",
};

type Text = typeof tr;
const s = (n: number) => (n === 1 ? "" : "s");

const en: Text = {
  headline: (n) => (n ? `If this disk fails, you lose work in ${n} project${s(n)}` : "If this disk fails, your work is safe"),
  headlineBusy: (done, total) => (total ? `Looked at ${done} of ${total} projects` : "Looking for projects"),
  rescan: "Scan again",
  folders: "Folders",
  search: "Find a project",
  board: "Disk space of your projects. Click a part to open the project.",
  work: "Your work",
  leftovers: "Build leftovers",
  clean: "Clean up leftovers",
  filter: { all: "All", only_here: "No copy", unpushed: "Not pushed", uncommitted: "Not committed", unknown: "Unreadable", safe: "Safe" },
  sort: "Sort",
  sorts: { risk: "By risk", leftovers: "By leftovers", recent: "By last work", name: "By name" },
  noMatch: "No project matches this search.",
  clearSearch: "Clear search",
  noProjects: "There are no projects in these folders.",
  back: "Back to the list",
  pick: "Choose a project to see its details.",
  summary: {
    noGit: "No git, no other copy known",
    noRemote: "No remote, only on this disk",
    empty: "No files",
    failed: "Git could not read this folder",
    commits: (n) => `${n} commit${s(n)} not pushed`,
    stashes: (n) => `${n} stash${n === 1 ? "" : "es"}`,
    changed: (n) => `${n} file${s(n)} changed`,
    untracked: (n) => `${n} new file${s(n)}`,
    safe: "Everything is on the remote",
  },
  lastWork: "Last work",
  branch: "Branch",
  detached: "Not on a branch",
  remote: "Remote",
  none: "None",
  inside: "Part of repository",
  size: "Size of your work",
  openFiles: "Open folder",
  openTerminal: "Open terminal",
  hide: "Hide from list",
  how: "To make it safe, run in a terminal",
  howWindows: "To make it safe, run in Git Bash",
  copy: "Copy",
  copied: "Copied",
  secretsTitle: "May be a password or key",
  secretsText: "Git does not ignore these files. The commands below add them to .gitignore. If one was pushed before, change that password too.",
  unpushed: "Commits not pushed",
  changed: "Changed files",
  untracked: "New files",
  more: (n) => `and ${n} more`,
  unreadable: (n) => `${n} folder${s(n)} could not be read, so sizes may be too small.`,
  compared: "Compared with the last contact with the remote. Tezgâh never goes online.",
  kind: { build: "The next build makes it again", packages: "The package manager downloads it again", cache: "Fills itself again" },
  sheetText: "What you select is deleted for good, not moved to the trash. Your source files stay, and the next build takes longer.",
  compressed: "This disk compresses files. Sizes are before compression, so much less space may really come free.",
  sheetEmpty: "There are no leftovers to clean up.",
  selectOld: "Select those untouched for 30 days",
  selectAll: "Select all",
  selectNone: "Select none",
  remove: (size) => (size ? `Delete ${size}` : "Delete"),
  removing: (done, total) => `Deleting: ${done} of ${total}`,
  removed: (size) => `${size} deleted.`,
  kept: (n) => `${n} folder${s(n)} not deleted:`,
  close: "Close",
  cancel: "Cancel",
  removeErrors: {
    not_allowed: "No longer there, or outside the folders you chose",
    not_leftover: "Not certain that it can be made again",
    tracked: "Git tracks files in it",
    in_use: (d) => `${d} is using it`,
    failed: (d) => `Some of it may be left: ${d}`,
  },
  welcome: "Where do you keep your projects?",
  welcomeText: "Tezgâh looks at the projects in the folder you choose. It shows which of them exist only on this disk and how many build leftovers have piled up. It changes nothing unless you ask.",
  chooseFolder: "Choose folder",
  addFolder: "Add folder",
  removeRoot: "Take off the list",
  foldersText: "Projects inside these folders are looked at.",
  hiddenTitle: "Hidden projects",
  show: "Show",
  language: "Language",
  languages: { system: "System language", tr: "Türkçe", en: "English" },
  error: "Something went wrong",
};

export const pick = (l: Language): { code: "tr" | "en"; t: Text } => {
  const code = l === "system" ? (navigator.language.toLowerCase().startsWith("tr") ? "tr" : "en") : l;
  return { code, t: code === "tr" ? tr : en };
};

export function summary(t: Text, p: Project): string {
  const g = p.git;
  const m = t.summary;
  if (g.state === "failed") return m.failed;
  if (g.state === "none") return p.files ? m.noGit : m.empty;
  if (!g.remote && p.files) return m.noRemote;
  const parts = [
    g.unpushed_total && m.commits(g.unpushed_total),
    g.stashes && m.stashes(g.stashes),
    g.changed_total && m.changed(g.changed_total),
    g.untracked_total && m.untracked(g.untracked_total),
  ].filter(Boolean);
  return parts.length ? parts.join(", ") : m.safe;
}

export function removeError(t: Text, e: RemoveError): string {
  const m = t.removeErrors[e.code];
  return typeof m === "function" ? m(e.detail ?? "") : m;
}

/** Decimal units, as file managers and disk makers use. */
export function size(code: string, bytes: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  while (bytes >= 999.5 && i < 4) {
    bytes /= 1000;
    i++;
  }
  const digits = i > 1 && bytes < 100 ? 1 : 0;
  return `${bytes.toLocaleString(code, { maximumFractionDigits: digits })} ${units[i]}`;
}

export function ago(code: string, time: number): string {
  if (!time) return "";
  const days = Math.floor((Date.now() / 1000 - time) / 86400);
  const f = new Intl.RelativeTimeFormat(code, { numeric: "auto" });
  if (days < 1) return f.format(0, "day");
  if (days < 14) return f.format(-days, "day");
  if (days < 60) return f.format(-Math.round(days / 7), "week");
  if (days < 700) return f.format(-Math.round(days / 30.4), "month");
  return f.format(-Math.round(days / 365), "year");
}

/** File names come from anyone's project, so nothing in them may reach the shell. */
const quote = (s: string) => `'${s.replace(/'/g, "'\\''")}'`;

/** What the user can run to get a copy elsewhere. Private by default. */
export function advice(p: Project, message: string): string[] {
  const g = p.git;
  if (g.state === "failed" || p.risk === "safe") return [];
  const commit = `git add -A && git commit -m "${message}"`;
  const repo = p.name.normalize("NFD").replace(/ı/g, "i").replace(/[^\w.-]+/g, "").replace(/^[-.]+/, "") || "project";
  const create = `gh repo create ${repo} --private --source=. --push`;
  // Without this, "git add -A" would commit gigabytes of leftovers, and passwords.
  const loose = g.state === "none" ? p.leftovers : p.leftovers.filter((l) => g.untracked.some((u) => u.endsWith("/") && `${l.name}/`.startsWith(u)));
  const ignored = [...new Set(loose.map((l) => `${l.name.split("/").pop()}/`)), ...p.secrets.map((f) => `/${f}`)];
  const ignore = ignored.length ? [`printf '%s\\n' '' ${ignored.map(quote).join(" ")} >> .gitignore`] : [];
  if (g.state === "none") return ["git init", ...ignore, commit, create];
  const out = [...ignore];
  if (g.stashes) out.push("git stash list");
  if (g.changed_total + g.untracked_total > 0) out.push("git status", g.inside ? `git add . && git commit -m "${message}"` : commit);
  out.push(g.remote ? "git push --all" : create);
  return out;
}
