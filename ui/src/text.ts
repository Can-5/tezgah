import type { BackupError, Language, Project, RemoveError, Risk } from "./api";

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
  filter: { all: "Hepsi", only_here: "Kopyası yok", unpushed: "Gönderilmemiş", uncommitted: "Kaydedilmemiş", unknown: "Okunamadı", backed_up: "Yedekli", safe: "Güvende" } as Record<Risk | "all", string>,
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
    remoteHere: "Uzak deposu da bu diskte",
    inner: (n: number) => `İçindeki ${n} depoda kopyasız iş var`,
    empty: "Dosya yok",
    failed: "Git bu klasörü okuyamadı",
    commits: (n: number) => `${n} commit gönderilmemiş`,
    stashes: (n: number) => `${n} rafa kaldırılmış değişiklik`,
    changed: (n: number) => `${n} dosya değişmiş`,
    untracked: (n: number) => `${n} yeni dosya`,
    safe: "Her şey uzak depoda",
    ignored: (n: number) => `Uzak depoda, yok sayılan ${n} öğe dışında`,
    backedUp: (when: string) => `Başka diskte yedeği var, ${when}`,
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
  inner: "İçindeki depolar",
  innerText: "Alt modüller ve iç içe depolar kendi geçmişini tutar. Dıştaki deponun gönderilmesi bunları korumaz.",
  innerRisk: { only_here: "Kopyası yok", unpushed: "Gönderilmemiş iş var", uncommitted: "Commit edilmemiş iş var", unknown: "Okunamadı", backed_up: "", safe: "" } as Record<Risk, string>,
  ignored: "Git'in yok saydıkları",
  ignoredText: "Bunlar uzak depoya gitmez, derleme artığı da değildir. Önemliyse yedeğini al.",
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
  really: (size: string) => `Diskte yaklaşık ${size} yer açıldı.`,
  sharedCache: "bütün projelerin ortak indirme önbelleği",
  looking: "Artıklar aranıyor",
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
  backup: {
    title: "Yedek al",
    text: "Her proje, geçmişi ve git'in yok saydığı dosyalarla birlikte tek dosyaya sıkıştırılır ve geri okunup denetlenir. Derleme artıkları girmez. Yedek şifrelenmez, içinde parola dosyaları olabilir.",
    folder: "Yedek klasörü",
    noFolder: "Henüz seçilmedi",
    choose: "Klasör seç",
    selectRisk: "Tehlikede olanları seç",
    run: (n: number) => (n ? `${n} projeyi yedekle` : "Yedekle"),
    busy: (name: string) => `Yedekleniyor: ${name}`,
    stop: "Durdur",
    done: (n: number, size: string) => (n ? `${n} proje yedeklendi, ${size}.` : "Hiçbir proje yedeklenmedi."),
    restore: "Geri almak için dosyayı arşiv programıyla aç ya da tar -xf ile çıkar.",
    failed: (n: number) => `${n} projede yedek alınamadı:`,
    last: "Son yedek",
  },
  backupErrors: {
    not_allowed: "Artık bu yerde değil ya da seçtiğin klasörlerin dışında",
    same_disk: "Bu klasör projeyle aynı diskte. Disk bozulursa yedek de gider. USB bellek, harici disk ya da ağ klasörü seç.",
    stopped: "Durduruldu",
    unreadable: (d: string) => `Okunamadı ya da o sırada değişti: ${d}`,
    failed: (d: string) => `Yazılamadı: ${d}`,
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
  filter: { all: "All", only_here: "No copy", unpushed: "Not pushed", uncommitted: "Not committed", unknown: "Unreadable", backed_up: "Backed up", safe: "Safe" },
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
    remoteHere: "Its remote is on this disk too",
    inner: (n) => `Work without a copy in ${n} ${n === 1 ? "repository" : "repositories"} inside`,
    empty: "No files",
    failed: "Git could not read this folder",
    commits: (n) => `${n} commit${s(n)} not pushed`,
    stashes: (n) => `${n} stash${n === 1 ? "" : "es"}`,
    changed: (n) => `${n} file${s(n)} changed`,
    untracked: (n) => `${n} new file${s(n)}`,
    safe: "Everything is on the remote",
    ignored: (n) => `On the remote, except ${n} ignored item${s(n)}`,
    backedUp: (when) => `Copy on another disk, ${when}`,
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
  inner: "Repositories inside",
  innerText: "Submodules and nested repositories keep a history of their own. Pushing the outer one does not protect them.",
  innerRisk: { only_here: "No copy", unpushed: "Work not pushed", uncommitted: "Work not committed", unknown: "Unreadable", backed_up: "", safe: "" },
  ignored: "Ignored by git",
  ignoredText: "These never reach the remote, and are no build leftovers either. If they matter, back them up.",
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
  really: (size) => `About ${size} came free on the disk.`,
  sharedCache: "download cache shared by all projects",
  looking: "Looking for leftovers",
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
  backup: {
    title: "Back up",
    text: "Each project goes into one compressed file, with its history and the files git ignores, and is read back to check it. Build leftovers stay out. The copy is not encrypted and may hold password files.",
    folder: "Backup folder",
    noFolder: "Not chosen yet",
    choose: "Choose folder",
    selectRisk: "Select those at risk",
    run: (n) => (n ? `Back up ${n} project${s(n)}` : "Back up"),
    busy: (name) => `Backing up: ${name}`,
    stop: "Stop",
    done: (n, size) => (n ? `${n} project${s(n)} backed up, ${size}.` : "No project was backed up."),
    restore: "To get one back, open the file with an archive program or unpack it with tar -xf.",
    failed: (n) => `${n} project${s(n)} could not be backed up:`,
    last: "Last backup",
  },
  backupErrors: {
    not_allowed: "No longer there, or outside the folders you chose",
    same_disk: "This folder is on the same disk as the project. If the disk fails, the copy is gone too. Choose a USB drive, an external disk or a network folder.",
    stopped: "Stopped",
    unreadable: (d) => `Could not be read, or changed meanwhile: ${d}`,
    failed: (d) => `Could not be written: ${d}`,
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

export function summary(t: Text, p: Project, code: string): string {
  const g = p.git;
  const m = t.summary;
  if (p.risk === "backed_up" && p.backup) return m.backedUp(ago(code, p.backup.time));
  if (g.state === "failed") return m.failed;
  if (g.state === "none") return p.files ? m.noGit : m.empty;
  if (!g.remote && p.files) return m.noRemote;
  if (g.remote_here && p.files) return m.remoteHere;
  const parts = [
    g.unpushed_total && m.commits(g.unpushed_total),
    g.stashes && m.stashes(g.stashes),
    g.changed_total && m.changed(g.changed_total),
    g.untracked_total && m.untracked(g.untracked_total),
    p.inner.length && m.inner(p.inner.length),
  ].filter(Boolean);
  return parts.length ? parts.join(", ") : p.ignored_total ? m.ignored(p.ignored_total) : m.safe;
}

export function removeError(t: Text, e: RemoveError): string {
  const m = t.removeErrors[e.code];
  return typeof m === "function" ? m(e.detail ?? "") : m;
}

export function backupError(t: Text, e: BackupError): string {
  const m = t.backupErrors[e.code] ?? String(e);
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

/** A file name as a line of .gitignore, where some characters stand for others. */
const pattern = (f: string) => `/${f.replace(/[\\*?[\]]/g, "\\$&").replace(/[\r\n]/g, "?").replace(/ $/, "\\ ")}`;

/** What the user can run to get a copy elsewhere. Private by default. */
export function advice(p: Project, message: string): string[] {
  const g = p.git;
  if (g.state === "failed" || p.risk === "safe") return [];
  const commit = `git add -A && git commit -m "${message}"`;
  const repo = p.name.normalize("NFD").replace(/ı/g, "i").replace(/[^\w.-]+/g, "").replace(/^[-.]+/, "") || "project";
  // "origin" is taken when the only remote lies on this disk.
  const other = g.state === "repo" && g.remote ? " --remote=github" : "";
  const create = `gh repo create ${repo} --private --source=.${other} --push`;
  // Without this, "git add -A" would commit gigabytes of leftovers, and passwords.
  const loose = g.state === "none" ? p.leftovers : p.leftovers.filter((l) => g.untracked.some((u) => u.endsWith("/") && `${l.name}/`.startsWith(u)));
  const ignored = [...new Set(loose.map((l) => `${l.name.split("/").pop()}/`)), ...p.secrets.map(pattern)];
  const ignore = ignored.length ? [`printf '%s\\n' '' ${ignored.map(quote).join(" ")} >> .gitignore`] : [];
  if (g.state === "none") return ["git init", ...ignore, commit, create];
  const out = [...ignore];
  if (g.stashes) out.push("git stash list");
  if (g.changed_total + g.untracked_total > 0) out.push("git status", g.inside ? `git add . && git commit -m "${message}"` : commit);
  if (!g.remote || g.remote_here) out.push(create);
  else if (out.length || g.unpushed_total) out.push("git push --all");
  for (const i of p.inner) out.push(`git -C ${quote(i.name)} status`);
  return out;
}
