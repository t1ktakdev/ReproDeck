import { useMemo, useRef, useState } from "react";
import { translatedValue, useI18n } from "../i18n";
import { relativeTime, sessionMeta } from "../lib/format";
import type { Session } from "../types";

type Props = { sessions: Session[]; onNew: () => void; onOpen: (id: string) => void };

export function SessionsView({ sessions, onNew, onOpen }: Props) {
  const { t, language } = useI18n();
  const [query, setQuery] = useState("");
  const search = useRef<HTMLInputElement>(null);
  const rows = useMemo(() => sessions.map(session => {
    const meta = sessionMeta(session);
    const state = translatedValue(t, "state", session.state);
    const index = [session.id, meta.title, meta.actual, session.state, state].join("\n").toLowerCase();
    return { session, meta, state, index };
  }), [sessions, t]);
  const terms = query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const visible = terms.length ? rows.filter(row => terms.every(term => row.index.includes(term))) : rows;
  const clear = () => { setQuery(""); search.current?.focus(); };
  return <section className="view-page root-page">
    <header className="view-heading app-page-heading">
      <div><h1>{t("sessions.title")}</h1><p>{t("sessions.description")}</p></div>
      <button className="button primary" onClick={onNew}>{t("nav.newSession")}</button>
    </header>
    {sessions.length === 0
      ? <div className="quiet-empty"><h3>{t("home.noSessions")}</h3><p>{t("home.noSessionsHelp")}</p></div>
      : <>
        <div className="row-actions" style={{ alignItems: "center", marginBottom: 12 }}>
          <input ref={search} type="search" value={query} style={{ minWidth: 0, flex: 1 }}
            aria-label={t("sessions.search")} placeholder={t("sessions.search")}
            onChange={event => setQuery(event.target.value)}
            onKeyDown={event => {
              if (event.key === "Escape" && query) { event.preventDefault(); event.stopPropagation(); clear(); }
            }} />
          <button type="button" className="button small" disabled={!query} onClick={clear}>{t("common.clear")}</button>
          <span role="status">{visible.length ? visible.length + " / " + rows.length : t("sessions.noMatch")}</span>
        </div>
        <div className="data-list sessions-table">
          {visible.map(({ session, meta, state }) =>
            <button className="data-row" key={session.id} onClick={() => onOpen(session.id)}>
              <div className="data-row-main"><strong>{meta.title || session.id}</strong><span>{meta.actual || session.id}</span></div>
              <span className="state-text">{state}</span>
              <time>{relativeTime(session.updated_at ?? session.created_at, language)}</time>
            </button>)}
        </div>
      </>}
  </section>;
}
