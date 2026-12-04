#!/usr/bin/env python3
"""Apple developer documentation mirror (Markdown, AI-friendly) with incremental sync.

Source: the public DocC JSON that powers developer.apple.com/documentation
        https://developer.apple.com/tutorials/data/<path>.json
Output: docs/<framework>/<symbol path>.md  (one page per symbol/article)
        index.db  (SQLite: page metadata + FTS5 search + ETags for incremental updates)

Commands:
  sync    [-f FRAMEWORK ...] [--fast] [--workers N]   download / update
  search  QUERY [-f FRAMEWORK] [-k KIND] [-n N]       search titles/abstracts
  show    PATH_OR_TITLE                               print a page
  list    [FRAMEWORK]                                 list frameworks / pages
  stats

Only the Python 3.8+ standard library is used.
"""
import argparse, concurrent.futures as cf, datetime, gzip, hashlib, json, os, re, sqlite3
import shutil, ssl, subprocess, sys, threading, time, urllib.error, urllib.request

ROOT = os.path.dirname(os.path.abspath(__file__))
DOCS = os.path.join(ROOT, "docs")
STATE = os.path.join(ROOT, "state")
DB_PATH = os.path.join(ROOT, "index.db")
BASE = "https://developer.apple.com"
DATA = BASE + "/tutorials/data"
UA = "Mozilla/5.0 (appledocs-mirror; personal offline reference)"

# ----------------------------------------------------------------------------- HTTP

_ctx = None
_ctx_lock = threading.Lock()

def ssl_context():
    """Default CA bundle first. If a local proxy re-signs TLS (CA only in the macOS keychain),
    fall back to certificates exported from the keychain. Verification is never disabled."""
    global _ctx
    with _ctx_lock:
        if _ctx is None:
            pem = os.path.join(STATE, "ca.pem")
            if sys.platform == "darwin" and (os.environ.get("https_proxy") or os.environ.get("HTTPS_PROXY")):
                if not os.path.exists(pem):
                    import subprocess
                    os.makedirs(STATE, exist_ok=True)
                    out = subprocess.run(["security", "find-certificate", "-a", "-p",
                                          "/Library/Keychains/System.keychain",
                                          "/System/Library/Keychains/SystemRootCertificates.keychain",
                                          os.path.expanduser("~/Library/Keychains/login.keychain-db")],
                                         stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout
                    with open(pem, "wb") as f:
                        f.write(out)
                _ctx = ssl.create_default_context(cafile=pem)
            else:
                _ctx = ssl.create_default_context()
    return _ctx

def _opener():
    """Apple's docs are public and reachable directly; a system/HTTP proxy often makes this
    slower or flakier, so ignore proxy env vars unless APPLEDOCS_PROXY is set explicitly."""
    proxy = os.environ.get("APPLEDOCS_PROXY")
    handlers = [urllib.request.ProxyHandler({"http": proxy, "https": proxy} if proxy else {})]
    return urllib.request.build_opener(*handlers, urllib.request.HTTPSHandler(context=ssl_context()))

_OPENERS = {}
def http_get(url, etag=None, retries=6, timeout=40):
    """Returns (status, body_bytes, etag, last_modified). status in 200/304/404; raises otherwise."""
    headers = {"User-Agent": UA, "Accept-Encoding": "gzip"}
    if etag:
        headers["If-None-Match"] = etag
    last = None
    for i in range(retries):
        try:
            req = urllib.request.Request(url, headers=headers)
            tid = threading.get_ident()
            op = _OPENERS.get(tid)
            if op is None:
                op = _OPENERS[tid] = _opener()
            with op.open(req, timeout=timeout) as r:
                body = r.read()
                if r.headers.get("Content-Encoding") == "gzip":
                    body = gzip.decompress(body)
                return 200, body, r.headers.get("ETag"), r.headers.get("Last-Modified")
        except urllib.error.HTTPError as e:
            if e.code == 304:
                return 304, b"", etag, None
            if e.code == 404:
                return 404, b"", None, None
            last = e
            if e.code not in (429, 500, 502, 503, 504):
                raise
        except Exception as e:  # network flakiness (proxy resets, timeouts, truncated reads)
            last = e
        time.sleep(min(1.5 * 2 ** i, 20))
    raise RuntimeError("giving up on %s: %r" % (url, last))

# ----------------------------------------------------------------------------- paths

SAFE = re.compile(r"[^A-Za-z0-9._()\-+,@~=!&$']")

def seg_name(seg):
    out = SAFE.sub("_", seg)
    if out != seg or len(out.encode()) > 180:
        out = out[:120] + "~" + hashlib.md5(seg.encode()).hexdigest()[:6]
    if out in (".", ".."):
        out = "_" + out
    return out

def file_for(path):
    """'/documentation/swiftui/view' -> 'swiftui/view.md' (relative to docs/)"""
    parts = [p for p in path.split("/") if p][1:]
    return "/".join(seg_name(p) for p in parts) + ".md"

def split_words(s):
    return re.sub(r"([a-z0-9])([A-Z])", r"\1 \2", re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1 \2", s))

# ----------------------------------------------------------------------------- DocC -> Markdown

def site_of(base):
    """https://developer.apple.com/tutorials/data -> https://developer.apple.com
       https://docs.swift.org/swift-book/data       -> https://docs.swift.org/swift-book"""
    return base.replace("/tutorials/data", "").replace("/data", "").rstrip("/")

class Renderer:
    def __init__(self, doc, path, site=BASE):
        self.doc, self.path, self.site = doc, path, site
        self.refs = doc.get("references", {})
        self.cur_dir = os.path.dirname(file_for(path))

    # links ---------------------------------------------------------------
    def link_for_url(self, url):
        if url.startswith("/documentation/"):
            rel = os.path.relpath(file_for(url.split("#")[0]), self.cur_dir or ".")
            return rel + (("#" + url.split("#", 1)[1]) if "#" in url else "")
        if url.startswith("/"):
            return BASE + url
        return url

    def ref_title(self, r):
        t = r.get("title")
        if t:
            return t
        return self.inline(r.get("titleInlineContent", [])) or r.get("identifier", "")

    def ref_link(self, ident, text=None, code=None):
        r = self.refs.get(ident)
        if not r:
            return text or ident.rsplit("/", 1)[-1]
        title = text or self.ref_title(r)
        if code is None:
            code = r.get("kind") == "symbol" and not text
        if code:
            title = "`%s`" % title
        url = r.get("url")
        if r.get("type") in ("link",) or (url or "").startswith("http"):
            return "[%s](%s)" % (title, url)
        if url and r.get("isActive", True) is not False:
            return "[%s](%s)" % (title, self.link_for_url(url))
        return title

    # inline --------------------------------------------------------------
    def inline(self, items):
        out = []
        for it in items or []:
            t = it.get("type")
            if t == "text":
                out.append(it.get("text", ""))
            elif t == "codeVoice":
                out.append("`%s`" % it.get("code", ""))
            elif t == "reference":
                ident = it.get("identifier", "")
                over = it.get("overridingTitleInlineContent")
                out.append(self.ref_link(ident, self.inline(over) if over else it.get("overridingTitle")))
            elif t == "strong" or t == "inlineHead":
                out.append("**%s**" % self.inline(it.get("inlineContent")))
            elif t in ("emphasis", "newTerm"):
                out.append("*%s*" % self.inline(it.get("inlineContent")))
            elif t == "strikethrough":
                out.append("~~%s~~" % self.inline(it.get("inlineContent")))
            elif t in ("superscript", "subscript"):
                out.append(self.inline(it.get("inlineContent")))
            elif t == "image":
                r = self.refs.get(it.get("identifier", ""), {})
                alt = r.get("alt") or ""
                vs = r.get("variants") or []
                u = vs[0].get("url") if vs else ""
                out.append("![%s](%s)" % (alt, self.link_for_url(u)) if u else alt)
            elif t == "link":
                out.append("[%s](%s)" % (it.get("title") or it.get("destination"), it.get("destination")))
            elif "inlineContent" in it:
                out.append(self.inline(it["inlineContent"]))
            elif "text" in it:
                out.append(it["text"])
        return "".join(out)

    # blocks --------------------------------------------------------------
    def blocks(self, items, level=2):
        parts = []
        for b in items or []:
            s = self.block(b, level)
            if s is not None and s != "":
                parts.append(s)
        return "\n\n".join(parts)

    def block(self, b, level):
        t = b.get("type")
        if t == "paragraph":
            return self.inline(b.get("inlineContent"))
        if t == "heading":
            return "#" * min(max(b.get("level", 2), 2), 6) + " " + b.get("text", "")
        if t == "codeListing":
            code = "\n".join(b.get("code", []))
            fence = "````" if "```" in code else "```"
            return "%s%s\n%s\n%s" % (fence, b.get("syntax") or "", code, fence)
        if t == "aside":
            name = b.get("name") or b.get("style", "note").capitalize()
            body = self.blocks(b.get("content"), level)
            return "\n".join("> " + l if l else ">" for l in ("**%s**\n\n%s" % (name, body)).split("\n"))
        if t in ("unorderedList", "orderedList"):
            lines = []
            for i, item in enumerate(b.get("items", []), 1):
                body = self.blocks(item.get("content"), level).split("\n")
                mark = "- " if t == "unorderedList" else "%d. " % i
                pad = " " * len(mark)
                lines.append(mark + body[0])
                lines.extend((pad + l) if l else "" for l in body[1:])
            return "\n".join(lines)
        if t == "table":
            rows = [[self.blocks(c, level).replace("\n\n", "<br>").replace("\n", " ").replace("|", "\\|")
                     for c in row] for row in b.get("rows", [])]
            if not rows:
                return ""
            n = max(len(r) for r in rows)
            rows = [r + [""] * (n - len(r)) for r in rows]
            head = rows[0] if b.get("header") in ("row", "both") else [""] * n
            body = rows[1:] if b.get("header") in ("row", "both") else rows
            return "\n".join(["| " + " | ".join(head) + " |", "|" + "---|" * n] +
                             ["| " + " | ".join(r) + " |" for r in body])
        if t == "termList":
            out = []
            for it in b.get("items", []):
                term = self.inline(it.get("term", {}).get("inlineContent"))
                d = self.blocks(it.get("definition", {}).get("content"), level)
                out.append("- **%s**: %s" % (term, d.replace("\n", "\n  ")))
            return "\n".join(out)
        if t == "small":
            return self.inline(b.get("inlineContent"))
        if t == "row":
            return self.blocks([c for col in b.get("columns", []) for c in col.get("content", [])], level)
        if t == "tabNavigator":
            return "\n\n".join("**%s**\n\n%s" % (tb.get("title", ""), self.blocks(tb.get("content"), level))
                               for tb in b.get("tabs", []))
        if t == "links":
            return "\n".join("- " + self.ref_link(i) for i in b.get("items", []))
        if t == "image":
            r = self.refs.get(b.get("identifier", ""), {})
            vs = r.get("variants") or []
            return "![%s](%s)" % (r.get("alt", ""), vs[0]["url"]) if vs else ""
        if t == "video":
            return ""
        if "inlineContent" in b:
            return self.inline(b["inlineContent"])
        if "content" in b:
            return self.blocks(b["content"], level)
        return ""

    # sections ------------------------------------------------------------
    def decl(self, sec):
        out = []
        for d in sec.get("declarations", []):
            code = "".join(tok.get("text", "") for tok in d.get("tokens", []))
            plats = ", ".join(d.get("platforms", []))
            lang = (d.get("languages") or ["swift"])[0]
            out.append("```%s\n%s\n```%s" % (lang, code, ("\n*Platforms: %s*" % plats) if plats and len(d.get("platforms", [])) < 20 and len(sec["declarations"]) > 1 else ""))
        return "\n\n".join(out)

    def params(self, sec):
        out = []
        for p in sec.get("parameters", []):
            body = self.blocks(p.get("content")).replace("\n\n", "\n\n  ")
            out.append("- `%s`: %s" % (p.get("name"), body))
        return "## Parameters\n\n" + "\n".join(out)

    def topic_list(self, sections, heading):
        if not sections:
            return ""
        out = ["## " + heading]
        for s in sections:
            if s.get("title"):
                out.append("### " + s["title"])
            if s.get("generated") is False:
                pass
            lines = []
            for ident in s.get("identifiers", []):
                r = self.refs.get(ident)
                line = "- " + self.ref_link(ident)
                if r:
                    ab = self.inline(r.get("abstract")).strip().replace("\n", " ")
                    if ab:
                        line += " — " + (ab if len(ab) <= 240 else ab[:237] + "...")
                    if r.get("deprecated"):
                        line += " *(deprecated)*"
                lines.append(line)
            out.append("\n".join(lines))
        return "\n\n".join(out)

    def platforms_line(self):
        out = []
        for p in self.doc.get("metadata", {}).get("platforms", []):
            s = "%s %s+" % (p.get("name"), p["introducedAt"]) if p.get("introducedAt") else p.get("name", "")
            if p.get("deprecatedAt"):
                s += " (deprecated %s)" % p["deprecatedAt"]
            if p.get("beta"):
                s += " (beta)"
            out.append(s)
        return ", ".join(out)

    def render(self):
        d, m = self.doc, self.doc.get("metadata", {})
        title = m.get("title") or self.path.rsplit("/", 1)[-1]
        plat = self.platforms_line()
        fm = ["---", "title: %s" % json.dumps(title, ensure_ascii=False),
              "path: %s" % self.path, "url: %s%s" % (self.site, self.path),
              "kind: %s" % (m.get("symbolKind") or m.get("role") or d.get("kind", ""))]
        if m.get("modules"):
            fm.append("module: %s" % ", ".join(x.get("name", "") for x in m["modules"]))
        if plat:
            fm.append("platforms: %s" % json.dumps(plat, ensure_ascii=False))
        fm.append("---")
        out = ["\n".join(fm), "# " + title]
        if m.get("roleHeading"):
            out.append("*%s*" % m["roleHeading"])
        ab = self.inline(d.get("abstract")).strip()
        if ab:
            out.append(ab)
        if plat:
            out.append("**Availability:** " + plat)
        for sec in d.get("primaryContentSections", []):
            k = sec.get("kind")
            if k == "declarations":
                out.append(self.decl(sec))
            elif k == "parameters":
                out.append(self.params(sec))
            elif k == "content":
                out.append(self.blocks(sec.get("content")))
            elif k == "mentions":
                out.append("## Mentioned in\n\n" + "\n".join("- " + self.ref_link(i) for i in sec.get("mentions", [])))
            elif k in ("properties", "attributes", "possibleValues", "restBody", "restParameters", "restResponses"):
                out.append("## " + (sec.get("title") or k) + "\n\n" +
                           "\n".join("- `%s`: %s" % (i.get("name", ""), self.blocks(i.get("content"))) for i in sec.get("items", sec.get("values", []))
                                     if isinstance(i, dict)))
            elif "content" in sec:
                out.append(self.blocks(sec["content"]))
        for sec in d.get("sections", []):  # tutorial-style / article sections
            if isinstance(sec, dict) and sec.get("content"):
                out.append(self.blocks(sec["content"]))
        out.append(self.topic_list(d.get("topicSections"), "Topics"))
        out.append(self.topic_list(d.get("defaultImplementationsSections"), "Default Implementations"))
        rel = d.get("relationshipsSections")
        if rel:
            out.append(self.topic_list(rel, "Relationships"))
        out.append(self.topic_list(d.get("seeAlsoSections"), "See Also"))
        return "\n\n".join(x for x in out if x and x.strip()) + "\n"

    def summary(self):
        d, m = self.doc, self.doc.get("metadata", {})
        return {
            "title": m.get("title") or self.path.rsplit("/", 1)[-1],
            "kind": m.get("symbolKind") or m.get("role") or d.get("kind", ""),
            "role_heading": m.get("roleHeading") or "",
            "abstract": self.inline(d.get("abstract")).strip(),
            "platforms": self.platforms_line(),
        }

# ----------------------------------------------------------------------------- DB

SCHEMA = """
CREATE TABLE IF NOT EXISTS pages(
  id INTEGER PRIMARY KEY AUTOINCREMENT, path TEXT UNIQUE NOT NULL, framework TEXT NOT NULL,
  title TEXT, kind TEXT, role_heading TEXT, abstract TEXT, platforms TEXT,
  file TEXT NOT NULL, etag TEXT, last_modified TEXT, checked_at REAL, updated_at REAL);
CREATE INDEX IF NOT EXISTS pages_fw ON pages(framework);
CREATE INDEX IF NOT EXISTS pages_title ON pages(title COLLATE NOCASE);
CREATE VIRTUAL TABLE IF NOT EXISTS fts USING fts5(title, words, abstract, path, tokenize='unicode61 remove_diacritics 2');
CREATE TABLE IF NOT EXISTS frameworks(name TEXT PRIMARY KEY, title TEXT, tags TEXT, pages INTEGER, synced_at REAL);
CREATE TABLE IF NOT EXISTS roots(root TEXT PRIMARY KEY, framework TEXT, title TEXT, added_at REAL);
"""

def open_db():
    c = sqlite3.connect(DB_PATH, timeout=60)
    c.executescript(SCHEMA)
    return c

# ----------------------------------------------------------------------------- sync

def walk_index(nodes, acc):
    for n in nodes:
        p = n.get("path")
        if p and not n.get("external") and p.startswith("/documentation/"):
            acc.add(p.lower() if False else p)
        walk_index(n.get("children", []), acc)

def list_frameworks():
    st, body, _, _ = http_get(DATA + "/documentation/technologies.json")
    t = json.loads(body)
    res = {}
    for sec in t.get("sections", []):
        for g in sec.get("groups", []):
            for tech in g.get("technologies", []):
                ident = tech.get("destination", {}).get("identifier", "")
                m = re.search(r"/documentation/([^/]+)$", ident)
                if m:
                    res[m.group(1).lower()] = {"title": tech.get("title"), "tags": ", ".join(tech.get("tags", []))}
    return res

def fetch_page(path, etag, base=None):
    st, body, et, lm = http_get(json_url(base or DATA, path), etag=etag)
    if st != 200:
        return st, None, None, None, None, []
    doc = json.loads(body)
    r = Renderer(doc, path, site_of(base or DATA))
    links = []
    for ref in doc.get("references", {}).values():
        u = ref.get("url") or ""
        if u.startswith("/") and "?" not in u:
            links.append(u.split("#")[0])
    return 200, r.render(), r.summary(), et, lm, links

def write_if_changed(rel, text):
    full = os.path.join(DOCS, rel)
    data = text.encode()
    try:
        with open(full, "rb") as f:
            if f.read() == data:
                return False
    except FileNotFoundError:
        os.makedirs(os.path.dirname(full), exist_ok=True)
    tmp = full + ".tmp"
    with open(tmp, "wb") as f:
        f.write(data)
    os.replace(tmp, full)
    return True

def remove_file(rel):
    full = os.path.join(DOCS, rel)
    try:
        os.remove(full)
    except FileNotFoundError:
        return
    d = os.path.dirname(full)
    while d != DOCS and d.startswith(DOCS):
        try:
            os.rmdir(d)  # only removes empty dirs
        except OSError:
            break
        d = os.path.dirname(d)

def upsert(db, path, fw, rel, s, et, lm, now):
    row = db.execute("SELECT id FROM pages WHERE path=?", (path,)).fetchone()
    if row:
        pid = row[0]
        db.execute("UPDATE pages SET framework=?,title=?,kind=?,role_heading=?,abstract=?,platforms=?,file=?,etag=?,last_modified=?,checked_at=?,updated_at=? WHERE id=?",
                   (fw, s["title"], s["kind"], s["role_heading"], s["abstract"], s["platforms"], rel, et, lm, now, now, pid))
        db.execute("DELETE FROM fts WHERE rowid=?", (pid,))
    else:
        cur = db.execute("INSERT INTO pages(path,framework,title,kind,role_heading,abstract,platforms,file,etag,last_modified,checked_at,updated_at) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)",
                         (path, fw, s["title"], s["kind"], s["role_heading"], s["abstract"], s["platforms"], rel, et, lm, now, now))
        pid = cur.lastrowid
    db.execute("INSERT INTO fts(rowid,title,words,abstract,path) VALUES(?,?,?,?,?)",
               (pid, s["title"], split_words(s["title"]), s["abstract"], path))

def delete_page(db, pid, rel):
    db.execute("DELETE FROM fts WHERE rowid=?", (pid,))
    db.execute("DELETE FROM pages WHERE id=?", (pid,))
    remove_file(rel)

def json_url(base, path):
    return base + path + ".json"

def sync_root(db, base, root_path, framework, workers=16, quiet=False):
    """Mirror any DocC site whose JSON lives at <base><path>.json (Apple uses
    https://developer.apple.com/tutorials/data). Walks the reference graph breadth-first,
    so new chapters/pages are picked up automatically on the next run."""
    from urllib.parse import urlparse
    prefix = "/" + "/".join([x for x in urlparse(root_path).path.split("/") if x][:2]) \
             if root_path.startswith("http") else "/" + "/".join([x for x in root_path.split("/") if x][:2])
    known = {r[0]: r[1:] for r in db.execute("SELECT path,id,file,etag,checked_at FROM pages WHERE framework=?", (framework,))}
    children = {}
    for q in known:  # so a 304 (unchanged page) still lets the crawl descend into its children
        children.setdefault(q.rsplit("/", 1)[0], []).append(q)
    frontier, seen, stats = [prefix], set(), {"new": 0, "changed": 0, "same": 0, "failed": 0}
    with cf.ThreadPoolExecutor(max_workers=workers) as ex:
        while frontier:
            batch, frontier = frontier[:400], frontier[400:]
            jobs = {p: ex.submit(fetch_page, p, known[p][2] if p in known else None, base)
                    for p in batch if p not in seen}
            for p, fut in jobs.items():
                seen.add(p)
                try:
                    st, text, summ, et, lm, links = fut.result()
                except Exception as e:
                    stats["failed"] += 1
                    continue
                if st == 304:
                    stats["same"] += 1
                    db.execute("UPDATE pages SET checked_at=? WHERE path=?", (time.time(), p))
                    frontier.extend(c for c in children.get(p, []) if c not in seen)
                    continue
                if st != 200 or not text:
                    if p in known:
                        delete_page(db, known[p][0], known[p][1])
                    continue
                rel = file_for(p)
                changed = write_if_changed(rel, text)
                upsert(db, p, framework, rel, summ, et, lm, time.time())
                if p in known:
                    stats["changed" if changed else "same"] += 1
                else:
                    stats["new"] += 1
                for u in links:  # keep walking this documentation root
                    if u.startswith(prefix + "/") and u not in seen:
                        frontier.append(u)
                db.commit()
            if not quiet:
                print("    %s: %d pages, %d new, %d changed, %d failed" %
                      (framework, len(seen), stats["new"], stats["changed"], stats["failed"]), flush=True)
    n = db.execute("SELECT COUNT(*) FROM pages WHERE framework=?", (framework,)).fetchone()[0]
    db.execute("INSERT OR REPLACE INTO frameworks VALUES(?,?,?,?,?)", (framework, framework, "extra root", n, time.time()))
    db.commit()
    return stats

def cmd_addroot(a):
    db = open_db()
    url = a.url
    if url.startswith("http"):
        from urllib.parse import urlparse
        u = urlparse(url.split(".json")[0])
        segs = [x for x in u.path.split("/") if x]
        # .../<site>/documentation/<root>/...  ->  base = scheme://host/<site>/data, root = /documentation/<root>
        if "documentation" in segs:
            i = segs.index("documentation")
            before = "/".join(segs[:i])                     # "swift-book/data" or "" on developer.apple.com
            base = "%s://%s/%s" % (u.scheme, u.netloc, before) if before else "%s://%s/tutorials/data" % (u.scheme, u.netloc)
            if not base.rstrip("/").endswith("/data"):
                base = base.rstrip("/") + "/data"
            root = "/documentation/" + segs[i + 1]
        else:
            sys.exit("URL must contain /documentation/<root>")
    else:
        sys.exit("pass a documentation root, e.g. https://docs.swift.org/swift-book/data/documentation/the-swift-programming-language")
    fw = [x for x in root.split("/") if x][-1]  # folder + framework = documentation root name
    os.makedirs(DOCS, exist_ok=True)
    print("root %s%s -> framework %s" % (base, root, fw))
    db.execute("INSERT OR REPLACE INTO roots VALUES(?,?,?,?)", (base + root, fw, a.name or fw, time.time()))
    db.commit()
    st = sync_root(db, base, root, fw, a.workers)
    write_overview(db)
    print("added %(new)d new, %(changed)d changed, %(same)d unchanged, %(failed)d failed" % st)

def cmd_sync(a):
    os.makedirs(DOCS, exist_ok=True)
    os.makedirs(os.path.join(STATE, "runs"), exist_ok=True)
    lock = os.path.join(STATE, "sync.pid")
    if os.path.exists(lock):
        try:
            os.kill(int(open(lock).read().strip()), 0)
            sys.exit("another sync is already running (pid %s); wait or remove %s" % (open(lock).read().strip(), lock))
        except (ProcessLookupError, ValueError):
            pass
    open(lock, "w").write(str(os.getpid()))
    db = open_db()
    t0 = time.time()
    print("fetching framework list ...", flush=True)
    fws = list_frameworks()
    if a.framework:
        want = [f.lower() for f in a.framework]
        for w in want:
            fws.setdefault(w, {"title": w, "tags": ""})
        fws = {k: v for k, v in fws.items() if k in want}
    keep_file = os.path.join(STATE, "keep.txt")
    if os.path.exists(keep_file):  # whitelist mode: only mirror the listed frameworks
        keep = {l.strip() for l in open(keep_file) if l.strip() and not l.startswith("#")}
        missing = sorted(keep - set(fws))
        fws = {k: v for k, v in fws.items() if k in keep}
        for m in missing:  # whitelisted but not listed in technologies.json
            fws[m] = {"title": m, "tags": ""}
        print("whitelist: %d frameworks (%d not in technologies.json: %s)" % (len(fws), len(missing), ", ".join(missing) or "-"), flush=True)
    skip_file = os.path.join(STATE, "skip.txt")
    skip = set(open(skip_file).read().split()) if os.path.exists(skip_file) else set()
    skip |= {x.lower() for x in (a.skip or [])}
    if a.skip:
        open(skip_file, "w").write("\n".join(sorted(skip)) + "\n")
    if skip:
        fws = {k: v for k, v in fws.items() if k not in skip}
        print("skipping: %s" % ", ".join(sorted(skip)), flush=True)
    print("%d frameworks" % len(fws), flush=True)

    log = {"added": [], "updated": [], "removed": [], "failed": []}
    totals = {"checked": 0, "unchanged": 0}
    lock = threading.Lock()
    ex = cf.ThreadPoolExecutor(max_workers=a.workers)
    fresh_cut = time.time() - a.fresh_hours * 3600

    for fi, (fw, meta) in enumerate(sorted(fws.items()), 1):
        # 1. page list from navigator index
        try:
            st, body, _, _ = http_get(DATA + "/index/" + fw)
        except Exception as e:
            print("[%d/%d] %s: index failed (%s), skipped" % (fi, len(fws), fw, e), flush=True)
            continue
        if st != 200:
            print("[%d/%d] %s: no index (HTTP %d), skipped" % (fi, len(fws), fw, st), flush=True)
            continue
        idx = json.loads(body)
        paths = set()
        for lang_nodes in idx.get("interfaceLanguages", {}).values():
            walk_index(lang_nodes, paths)
        paths.add("/documentation/" + fw)
        paths = {p for p in paths if p.lower().startswith("/documentation/" + fw)}

        known = {r[0]: r[1:] for r in db.execute("SELECT path,id,file,etag,checked_at FROM pages WHERE framework=?", (fw,))}
        new = sorted(paths - set(known))
        gone = sorted(set(known) - paths) if len(paths) > 0 else []
        old = [] if a.fast else [p for p in sorted(paths & set(known)) if (known[p][3] or 0) < fresh_cut]
        todo = new + old
        print("[%d/%d] %s: %d pages (%d new, %d to recheck, %d removed)" %
              (fi, len(fws), fw, len(paths), len(new), len(old), len(gone)), flush=True)

        # 2. remove pages Apple no longer lists
        for p in gone:
            delete_page(db, known[p][0], known[p][1])
            log["removed"].append(p)

        # 3. fetch in batches (DB writes stay on the main thread)
        def work(p):
            etag = known[p][2] if p in known else None
            try:
                return p, fetch_page(p, etag)
            except Exception as e:
                return p, e

        done = 0
        for i in range(0, len(todo), 400):
            for p, res in ex.map(work, todo[i:i + 400]):
                done += 1
                now = time.time()
                if isinstance(res, Exception):
                    log["failed"].append("%s %s" % (p, res))
                    continue
                st, text, summ, et, lm, _links = res
                totals["checked"] += 1
                if st == 304:
                    totals["unchanged"] += 1
                    db.execute("UPDATE pages SET checked_at=? WHERE path=?", (now, p))
                elif st == 404:
                    if p in known:
                        delete_page(db, known[p][0], known[p][1])
                        log["removed"].append(p)
                else:
                    rel = file_for(p)
                    changed = write_if_changed(rel, text)
                    upsert(db, p, fw, rel, summ, et, lm, now)
                    if p not in known:
                        log["added"].append(p)
                    elif changed:
                        log["updated"].append(p)
                    else:
                        totals["unchanged"] += 1
            db.commit()
            print("    %s: %d/%d" % (fw, done, len(todo)), flush=True)
        n = db.execute("SELECT COUNT(*) FROM pages WHERE framework=?", (fw,)).fetchone()[0]
        db.execute("INSERT OR REPLACE INTO frameworks VALUES(?,?,?,?,?)", (fw, meta["title"], meta["tags"], n, time.time()))
        db.commit()

    ex.shutdown()
    for root_url, fw, title, _ in db.execute("SELECT root,framework,title,added_at FROM roots").fetchall():
        from urllib.parse import urlparse
        u = urlparse(root_url)
        before = [x for x in u.path.split("/documentation/")[0].split("/") if x]
        base = "%s://%s%s" % (u.scheme, u.netloc, "/" + "/".join(before) if before else "/tutorials/data")
        root_path = "/documentation/" + u.path.split("/documentation/")[1]
        print("[root] %s (%s)" % (fw, root_url), flush=True)
        sync_root(db, base, root_path, fw, a.workers)
    write_overview(db)
    ts = datetime.datetime.now().strftime("%Y%m%d-%H%M%S")
    with open(os.path.join(STATE, "runs", ts + ".txt"), "w") as f:
        for k in ("added", "updated", "removed", "failed"):
            for p in log[k]:
                f.write("%s %s\n" % (k.upper()[0], p))
    try:
        os.remove(os.path.join(STATE, "sync.pid"))
    except OSError:
        pass
    print("\ndone in %.0fs: +%d added, ~%d updated, -%d removed, %d unchanged, %d failed (retry by re-running sync)\nchange list: state/runs/%s.txt"
          % (time.time() - t0, len(log["added"]), len(log["updated"]), len(log["removed"]),
             totals["unchanged"], len(log["failed"]), ts))
    for x in log["failed"][:10]:
        print("  FAILED", x)

def write_overview(db):
    os.makedirs(DOCS, exist_ok=True)
    rows = db.execute("""SELECT f.name,f.title,f.pages,COALESCE(p.abstract,'') FROM frameworks f
                         LEFT JOIN pages p ON p.path='/documentation/'||f.name ORDER BY f.name""").fetchall()
    lines = ["# Apple documentation frameworks", "",
             "Generated %s. Each entry links to the framework root page; its Topics section lists everything below it." %
             datetime.datetime.now().strftime("%Y-%m-%d %H:%M"), ""]
    for name, title, n, ab in rows:
        lines.append("- [%s](%s.md) (`%s`, %d pages)%s" % (title or name, seg_name(name), name, n, (" — " + ab[:160]) if ab else ""))
    with open(os.path.join(DOCS, "_frameworks.md"), "w") as f:
        f.write("\n".join(lines) + "\n")

# ----------------------------------------------------------------------------- query commands

def fts_query(q):
    """Build an FTS5 query: the raw phrase, plus the same words split at camelCase
    boundaries (so `onAppear` also finds pages titled "onAppear(perform:)")."""
    raw = '"%s"*' % q.replace('"', " ")
    words = split_words(q)
    if words == q:
        return "(%s)" % raw
    return "(%s) OR (\"%s\"*)" % (raw, words)

def fts_query_loose(q):
    toks = re.findall(r"[^\W_]+", split_words(q)) or [q]
    return " AND ".join('"%s"*' % t for t in toks)

def cmd_search(a):
    db = open_db()
    q = " ".join(a.query)
    where, args = "", []
    if a.framework:
        where += " AND p.framework=?"
        args.append(a.framework.lower())
    if a.kind:
        where += " AND p.kind=?"
        args.append(a.kind)
    sql = """SELECT p.path,p.kind,p.title,p.abstract,p.file FROM fts JOIN pages p ON p.id=fts.rowid
             WHERE fts MATCH ?%s
             ORDER BY CASE WHEN lower(p.title)=lower(?) THEN 0
                           WHEN lower(p.title) LIKE lower(?)||'%%' THEN 1
                           WHEN lower(p.title) LIKE '%%'||lower(?)||'%%' THEN 2 ELSE 3 END,
                      bm25(fts, 10.0, 6.0, 1.0, 0.5) LIMIT ?""" % where
    order = [q, q, q, a.n]  # the three CASE comparisons, then LIMIT
    rows = db.execute(sql, [fts_query(q)] + args + order).fetchall()
    if len(rows) < min(3, a.n):  # e.g. "view that lays out": phrase fails, fall back to all words
        rows += db.execute(sql, [fts_query_loose(q)] + args + order).fetchall()
        seen, uniq = set(), []
        for r in rows:
            if r[0] not in seen:
                seen.add(r[0])
                uniq.append(r)
        rows = uniq[:a.n]
    if not rows:
        print("no matches")
    for path, kind, title, ab, f in rows[:a.n]:
        print("%s  [%s]  %s\n    docs/%s\n    %s" % (path, kind, title, f, (ab or "")[:200]))

def cmd_show(a):
    db = open_db()
    key = a.target.strip()
    if key.startswith("http"):
        key = "/" + key.split("://", 1)[1].split("/", 1)[1].split("#")[0].split("?")[0].lstrip("/")
    if key.startswith("docs/"):
        path = os.path.join(ROOT, key)
        if not os.path.exists(path):
            sys.exit("no such file: %s" % key)
        sys.stdout.write(open(path, encoding="utf-8").read())
        return
    row = db.execute("SELECT file FROM pages WHERE path=? OR path=?",
                     (key, "/documentation/" + key.strip("/").lower())).fetchone()
    if not row:
        row = db.execute("SELECT file FROM pages WHERE path=? COLLATE NOCASE", (key,)).fetchone()
    if not row:
        row = db.execute("SELECT file FROM pages WHERE title=? COLLATE NOCASE ORDER BY length(path) LIMIT 1",
                         (key,)).fetchone()
    if not row:
        sys.exit("not found: %s  (try: appledocs.py search %s)" % (key, key))
    with open(os.path.join(DOCS, row[0]), encoding="utf-8") as f:
        sys.stdout.write(f.read())

def cmd_list(a):
    db = open_db()
    if a.framework:
        for p, k, t in db.execute("SELECT path,kind,title FROM pages WHERE framework=? ORDER BY path", (a.framework.lower(),)):
            print("%s  [%s]  %s" % (p, k, t))
    else:
        for n, t, c in db.execute("SELECT name,title,pages FROM frameworks ORDER BY name"):
            print("%-40s %7d  %s" % (n, c, t))

def cmd_changes(a):
    db = open_db()
    since = a.since
    if re.match(r"^\d+ ?(day|hour|week|month)s? ago$", since):
        n, unit, _ = since.split()
        mult = {"hour": 3600, "day": 86400, "week": 604800, "month": 2592000}[unit.rstrip("s")]
        ts = time.time() - int(n) * mult
    else:
        try:
            ts = time.mktime(datetime.datetime.strptime(since, "%Y-%m-%d").timetuple())
        except ValueError:
            sys.exit("--since accepts '7 days ago', '12 hours ago' or 2026-11-01")
    rows = db.execute("""SELECT framework,path,title,kind FROM pages WHERE updated_at>? ORDER BY framework,path""", (ts,)).fetchall()
    cur = None
    for fw, path, title, kind in rows:
        if fw != cur:
            print("\n## %s (%d)" % (fw, sum(1 for r in rows if r[0] == fw)))
            cur = fw
        print("  %s  [%s]  %s" % (path, kind, title))
    print("\n%d pages changed since %s" % (len(rows), datetime.datetime.fromtimestamp(ts).strftime("%Y-%m-%d %H:%M")))

def cmd_grep(a):
    """Full-text search inside the Markdown pages (ripgrep when available, else pure Python)."""
    targets = [os.path.join(DOCS, f.lower()) for f in a.framework] if a.framework else [DOCS]
    if shutil.which("rg"):
        cmd = ["rg", "-l"] if a.files_only else ["rg", "-n", "--no-heading", "--max-columns", "240",
                                                  "--max-count", str(a.per_file)]
        if a.ignore_case:
            cmd.insert(1, "-i")
        cmd += [a.pattern] + targets
        p = subprocess.run(cmd, stdout=subprocess.PIPE, universal_newlines=True)
        lines = p.stdout.splitlines()
    else:
        rx = re.compile(a.pattern, re.I if a.ignore_case else 0)
        lines = []
        for t in targets:
            for d, _, fs in os.walk(t):
                for f in fs:
                    fp = os.path.join(d, f)
                    try:
                        hit = [i for i, line in enumerate(open(fp, encoding="utf-8"), 1) if rx.search(line)]
                    except UnicodeDecodeError:
                        continue
                    if hit:
                        lines.append(fp if a.files_only else "%s:%d" % (fp, hit[0]))
    rel = lambda x: x.replace(DOCS + os.sep, "docs/")
    print("\n".join(rel(l) for l in lines[:a.n]))
    if len(lines) > a.n:
        print("... %d more matches (use -n)" % (len(lines) - a.n))
    elif not lines:
        print("no matches")

FRONT = re.compile(r"^---\n(.*?)\n---\n", re.S)

def read_frontmatter(path):
    with open(path, encoding="utf-8") as f:
        head = f.read(2000)
    m = FRONT.match(head)
    out = {}
    if m:
        for line in m.group(1).splitlines():
            k, _, v = line.partition(": ")
            v = v.strip()
            if v.startswith('"') and v.endswith('"'):
                try:
                    v = json.loads(v)
                except ValueError:
                    v = v[1:-1]
            out[k.strip()] = v
    return out

def cmd_reindex(a):
    """Rebuild index.db (metadata + FTS) from docs/**.md. The repository only needs the Markdown:
    a fresh clone can run this instead of downloading 100k pages again."""
    if a.clean and os.path.exists(DB_PATH):
        os.remove(DB_PATH)
    db = open_db()
    db.execute("DELETE FROM fts")
    db.execute("DELETE FROM pages")
    db.execute("DELETE FROM frameworks")
    db.commit()
    now = time.time()
    counted = {}
    n = 0
    for d, _, fs in os.walk(DOCS):
        for f in fs:
            if not f.endswith(".md") or f in ("_frameworks.md", "_frameworks~"):
                continue
            full = os.path.join(d, f)
            fm = read_frontmatter(full)
            path = fm.get("path")
            if not path:
                continue
            rel = os.path.relpath(full, DOCS).replace(os.sep, "/")
            fw = rel.split("/")[0] if "/" in rel else rel[:-3]  # framework root pages live at docs/<fw>.md
            s = {"title": fm.get("title", f[:-3]), "kind": fm.get("kind", ""),
                 "role_heading": "", "abstract": "", "platforms": fm.get("platforms", "")}
            # summary lives in the body: "Abstract" paragraph right after the H1 block
            with open(full, encoding="utf-8") as fh:
                body = fh.read()
            m = re.search(r"\n# [^\n]+\n\n(?:\*[^\n]+\*\n\n)?(?:\*\*Availability:\*\*[^\n]*\n\n)?([^\n#>*`]+)", body)
            if m:
                s["abstract"] = m.group(1).strip()
            upsert(db, path, fw, rel, s, None, None, now)
            counted[fw] = counted.get(fw, 0) + 1
            n += 1
            if n % 2000 == 0:
                db.commit()
                print("  %d pages" % n, flush=True)
    for fw, c in counted.items():
        db.execute("INSERT OR REPLACE INTO frameworks VALUES(?,?,?,?,?)", (fw, fw, "", c, now))
    db.commit()
    db.execute("VACUUM")
    db.close()
    print("reindexed %d pages from %d frameworks" % (n, len(counted)))

def cmd_maintain(a):
    """Compact the index (reclaims pages freed by dropped frameworks) and refresh query stats."""
    db = open_db()
    db.execute("PRAGMA journal_mode=DELETE")
    db.commit()
    old = os.path.getsize(DB_PATH) / 1e6
    db.execute("VACUUM")
    db.execute("ANALYZE")
    db.execute("PRAGMA optimize")
    db.close()
    print("index.db: %.0f MB -> %.0f MB" % (old, os.path.getsize(DB_PATH) / 1e6))

def cmd_drop(a):
    """Remove frameworks from docs/ and the index (e.g. kernel/iokit/driverkit are rarely needed
    for app development but make up most of the file count)."""
    db = open_db()
    for fw in a.framework:
        fw = fw.lower()
        rows = db.execute("SELECT id,file FROM pages WHERE framework=?", (fw,)).fetchall()
        if not rows and not os.path.isdir(os.path.join(DOCS, fw)):
            print("not mirrored: %s" % fw)
            continue
        for pid, rel in rows:
            delete_page(db, pid, rel)
        db.execute("DELETE FROM frameworks WHERE name=?", (fw,))
        db.execute("DELETE FROM roots WHERE framework=?", (fw,))
        db.commit()
        print("dropped %-24s %6d pages" % (fw, len(rows)))
    write_overview(db)

def cmd_stats(a):
    db = open_db()
    print("pages:", db.execute("SELECT COUNT(*) FROM pages").fetchone()[0])
    print("frameworks:", db.execute("SELECT COUNT(*) FROM frameworks").fetchone()[0])
    r = db.execute("SELECT MIN(checked_at),MAX(checked_at) FROM pages").fetchone()
    if r[0]:
        f = lambda x: datetime.datetime.fromtimestamp(x).strftime("%Y-%m-%d %H:%M")
        print("last checked: oldest %s, newest %s" % (f(r[0]), f(r[1])))
    files = [os.path.join(d, x) for d, _, fs in os.walk(DOCS) for x in fs]
    real = sum(os.path.getsize(f) for f in files)
    alloc = sum(os.stat(f).st_blocks * 512 for f in files)
    print("files: %d, %.0f MB of content, %.0f MB allocated on disk" % (len(files), real / 1e6, alloc / 1e6))
    print("index.db: %.0f MB" % (os.path.getsize(DB_PATH) / 1e6))

def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sp = ap.add_subparsers(dest="cmd", required=True)
    s = sp.add_parser("sync"); s.set_defaults(fn=cmd_sync)
    s.add_argument("-f", "--framework", nargs="+", help="only these frameworks, e.g. swiftui uikit")
    s.add_argument("--fast", action="store_true", help="only add new / remove deleted pages; skip re-checking existing ones")
    s.add_argument("--workers", type=int, default=16)
    s.add_argument("--fresh-hours", type=float, default=1.0, help="skip pages checked within this many hours (lets an interrupted run resume quickly)")
    s.add_argument("--skip", nargs="+", help="frameworks to ignore from now on (saved to state/skip.txt)")
    s = sp.add_parser("search"); s.set_defaults(fn=cmd_search)
    s.add_argument("query", nargs="+"); s.add_argument("-f", "--framework"); s.add_argument("-k", "--kind"); s.add_argument("-n", type=int, default=20)
    s = sp.add_parser("show"); s.set_defaults(fn=cmd_show); s.add_argument("target")
    s = sp.add_parser("list"); s.set_defaults(fn=cmd_list); s.add_argument("framework", nargs="?")
    s = sp.add_parser("addroot", help="mirror another DocC site (e.g. the Swift book on docs.swift.org)")
    s.set_defaults(fn=cmd_addroot); s.add_argument("url"); s.add_argument("-n", "--name"); s.add_argument("--workers", type=int, default=16)
    s = sp.add_parser("changes", help="what changed recently")
    s.set_defaults(fn=cmd_changes); s.add_argument("--since", default="7 days ago")
    s = sp.add_parser("grep", help="full-text search inside the pages (ripgrep)")
    s.set_defaults(fn=cmd_grep); s.add_argument("pattern"); s.add_argument("-f", "--framework", nargs="+")
    s.add_argument("-i", "--ignore-case", action="store_true"); s.add_argument("-l", "--files-only", action="store_true")
    s.add_argument("-n", "--limit", dest="n", type=int, default=40); s.add_argument("--per-file", type=int, default=2)
    s = sp.add_parser("drop", help="remove frameworks from the mirror")
    s.set_defaults(fn=cmd_drop); s.add_argument("framework", nargs="+")
    s = sp.add_parser("reindex", help="rebuild index.db from docs/*.md (no network needed)")
    s.set_defaults(fn=cmd_reindex); s.add_argument("--clean", action="store_true", help="delete index.db first")
    s = sp.add_parser("maintain", help="VACUUM / ANALYZE the index")
    s.set_defaults(fn=cmd_maintain)
    s = sp.add_parser("stats"); s.set_defaults(fn=cmd_stats)
    a = ap.parse_args()
    a.fn(a)

if __name__ == "__main__":
    main()
