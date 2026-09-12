import { useEffect, useState } from "react";
import { api, Project, ResultSet, streamSyncProgress } from "./api";

type Tab = "projects" | "sql";

export function App() {
  const [tab, setTab] = useState<Tab>("projects");
  return (
    <div style={{ fontFamily: "system-ui, sans-serif", padding: 24, maxWidth: 1000, margin: "0 auto" }}>
      <h1>go-jira-rs</h1>
      <nav style={{ display: "flex", gap: 12, marginBottom: 16 }}>
        <button onClick={() => setTab("projects")} disabled={tab === "projects"}>
          Projects
        </button>
        <button onClick={() => setTab("sql")} disabled={tab === "sql"}>
          SQL
        </button>
      </nav>
      {tab === "projects" ? <Projects /> : <SqlConsole />}
    </div>
  );
}

function Projects() {
  const [projects, setProjects] = useState<Project[]>([]);
  const [status, setStatus] = useState("");

  const reload = () => api.projectsList().then((r) => setProjects(r.projects)).catch((e) => setStatus(String(e)));
  useEffect(() => {
    reload();
  }, []);

  const fetchRemote = async () => {
    setStatus("Fetching from Jira…");
    try {
      const r = await api.projectsFetch();
      setProjects(r.projects);
      setStatus(`Fetched ${r.projects.length} projects.`);
    } catch (e) {
      setStatus(String(e));
    }
  };

  const toggle = async (p: Project) => {
    if (p.enabled) await api.projectsDisable(p.key);
    else await api.projectsEnable(p.key);
    reload();
  };

  const sync = (key: string) => {
    setStatus(`Syncing ${key}…`);
    streamSyncProgress(
      key,
      (prog) => setStatus(`[${prog.phase}] ${prog.processed}/${prog.total ?? "?"} — ${prog.message}`),
      () => {
        setStatus(`Sync of ${key} complete.`);
        reload();
      },
    );
  };

  return (
    <section>
      <button onClick={fetchRemote}>Fetch from Jira</button>
      <p>{status}</p>
      <table cellPadding={6} style={{ borderCollapse: "collapse", width: "100%" }}>
        <thead>
          <tr>
            <th align="left">Key</th>
            <th align="left">Name</th>
            <th>Enabled</th>
            <th>Last synced</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {projects.map((p) => (
            <tr key={p.key} style={{ borderTop: "1px solid #ddd" }}>
              <td>{p.key}</td>
              <td>{p.name}</td>
              <td align="center">
                <input type="checkbox" checked={p.enabled} onChange={() => toggle(p)} />
              </td>
              <td align="center">{p.lastSynced ?? "—"}</td>
              <td>
                <button onClick={() => sync(p.key)} disabled={!p.enabled}>
                  Sync
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}

function SqlConsole() {
  const [project, setProject] = useState("");
  const [sql, setSql] = useState("SELECT key, status, assignee FROM issues LIMIT 50");
  const [result, setResult] = useState<ResultSet | null>(null);
  const [error, setError] = useState("");

  const run = async () => {
    setError("");
    try {
      const r = await api.sqlExecute(project, sql);
      setResult(r.result);
    } catch (e) {
      setError(String(e));
      setResult(null);
    }
  };

  return (
    <section>
      <div style={{ display: "flex", gap: 8, marginBottom: 8 }}>
        <input placeholder="PROJECT KEY" value={project} onChange={(e) => setProject(e.target.value)} />
        <button onClick={run}>Run</button>
      </div>
      <textarea value={sql} onChange={(e) => setSql(e.target.value)} rows={4} style={{ width: "100%" }} />
      {error && <p style={{ color: "crimson" }}>{error}</p>}
      {result && (
        <table cellPadding={6} style={{ borderCollapse: "collapse", marginTop: 12 }}>
          <thead>
            <tr>
              {result.columns.map((c) => (
                <th key={c.name} align="left">
                  {c.name}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {result.rows.map((row, i) => (
              <tr key={i} style={{ borderTop: "1px solid #ddd" }}>
                {row.map((cell, j) => (
                  <td key={j}>{String(cell ?? "")}</td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}
