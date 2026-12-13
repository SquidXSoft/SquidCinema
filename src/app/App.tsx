import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Activity, AudioLines, Bookmark, Clapperboard, Compass, Film, FolderPlus, House, Languages, Library, LockKeyhole, MonitorPlay, Plus, Search, Settings, Sparkles, Tv, Users, Video, X } from "lucide-react";
import type { Language, Profile, ProfileKind } from "./types";
import { t } from "../locales/translations";

type Section = "home" | "explore" | "watchlist" | "movies" | "shows" | "music" | "videos" | "collections" | "statistics" | "profiles" | "settings";
const avatarOptions = ["🦑", "🎬", "🍿", "🌙", "🚀", "🐙"];

function App() {
  const [language, setLanguage] = useState<Language>("fr");
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [activeProfile, setActiveProfile] = useState<Profile | null>(null);
  const [section, setSection] = useState<Section>("home");
  const [showCreate, setShowCreate] = useState(false);
  const [name, setName] = useState("");
  const [kind, setKind] = useState<ProfileKind>("Standard");
  const [avatar, setAvatar] = useState("🦑");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const copy = useMemo(() => t(language), [language]);

  async function refreshProfiles() {
    try {
      const result = await invoke<Profile[]>("list_profiles");
      setProfiles(result);
      setError("");
    } catch {
      setError(language === "fr" ? "La base de données est inaccessible. Lancez SquidCinema avec Tauri." : "The database is unavailable. Launch SquidCinema through Tauri.");
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => { void refreshProfiles(); }, []);

  async function createProfile() {
    if (!name.trim()) return;
    try {
      const created = await invoke<Profile>("create_profile", { name: name.trim(), avatar, kind });
      setProfiles((current) => [...current, created]);
      setName(""); setKind("Standard"); setAvatar("🦑"); setShowCreate(false);
    } catch (e) {
      setError(String(e));
    }
  }

  const nav: { id: Section; label: string; icon: typeof House; group: string }[] = [
    { id: "home", label: copy.home, icon: House, group: "discover" },
    { id: "explore", label: copy.explore, icon: Compass, group: "discover" },
    { id: "watchlist", label: copy.watchlist, icon: Bookmark, group: "discover" },
    { id: "movies", label: copy.movies, icon: Clapperboard, group: "library" },
    { id: "shows", label: copy.shows, icon: Tv, group: "library" },
    { id: "music", label: copy.music, icon: AudioLines, group: "library" },
    { id: "videos", label: copy.videos, icon: Video, group: "library" },
    { id: "collections", label: copy.collections, icon: Library, group: "library" },
    { id: "statistics", label: copy.statistics, icon: Activity, group: "personal" },
    { id: "profiles", label: copy.profiles, icon: Users, group: "personal" },
    { id: "settings", label: copy.settings, icon: Settings, group: "personal" },
  ];

  if (!activeProfile) return (
    <main className="profile-screen">
      <div className="ambient ambient-one" /><div className="ambient ambient-two" />
      <header className="topbar"><Brand /><button className="language-button" onClick={() => setLanguage(language === "fr" ? "en" : "fr")}><Languages size={16}/>{language.toUpperCase()}</button></header>
      <section className="profile-content">
        <div className="eyebrow"><Sparkles size={14}/>{copy.eyebrow}</div>
        <h1>{copy.title}</h1><p className="profile-subtitle">{copy.subtitle}</p>
        {loading ? <div className="loading-state">{language === "fr" ? "Chargement des profils…" : "Loading profiles…"}</div> : <div className="profile-grid">
          {profiles.map((profile) => <button className="profile-card" key={profile.id} onClick={() => setActiveProfile(profile)}><span className="avatar">{profile.avatar}</span><span className="profile-name">{profile.name}</span><span className="profile-kind">{profile.kind === "Administrator" ? copy.administrator : profile.kind === "Child" ? copy.child : copy.standard}</span>{profile.pinEnabled && <LockKeyhole className="profile-lock" size={14}/>}</button>)}
          <button className="profile-card add-card" onClick={() => setShowCreate(true)}><span className="add-avatar"><Plus size={27}/></span><span className="profile-name">{copy.addProfile}</span><span className="profile-kind">&nbsp;</span></button>
        </div>}
        {profiles.length === 0 && !loading && <div className="empty-profiles"><Users size={20}/><strong>{copy.empty}</strong><span>{copy.emptyHint}</span><button className="primary-button compact" onClick={() => setShowCreate(true)}><Plus size={16}/>{copy.addProfile}</button></div>}
        {error && <div className="error-message">{error}</div>}
      </section>
      <footer className="screen-footer"><span>© Squid Software</span><span>{copy.version}</span></footer>
      {showCreate && <div className="modal-backdrop" onMouseDown={(e) => e.target === e.currentTarget && setShowCreate(false)}><section className="modal"><div className="modal-heading"><div><span className="eyebrow">SQUIDCINEMA</span><h2>{copy.createTitle}</h2></div><button className="icon-button" onClick={() => setShowCreate(false)}><X size={19}/></button></div><label>{copy.name}</label><input autoFocus value={name} onChange={(e) => setName(e.target.value)} placeholder={language === "fr" ? "Ex. Alex" : "e.g. Alex"} maxLength={32}/><label>{language === "fr" ? "Avatar" : "Avatar"}</label><div className="avatar-picker">{avatarOptions.map((item) => <button key={item} className={avatar === item ? "avatar-choice selected" : "avatar-choice"} onClick={() => setAvatar(item)}>{item}</button>)}</div><label>{copy.profileType}</label><select value={kind} onChange={(e) => setKind(e.target.value as ProfileKind)}><option value="Administrator">{copy.administrator}</option><option value="Standard">{copy.standard}</option><option value="Child">{copy.child}</option></select><div className="modal-actions"><button className="secondary-button" onClick={() => setShowCreate(false)}>{copy.cancel}</button><button className="primary-button" disabled={!name.trim()} onClick={() => void createProfile()}>{copy.create}</button></div></section></div>}
    </main>
  );

  return <main className="app-shell"><aside className="sidebar"><Brand compact/><div className="sidebar-profile"><span className="mini-avatar">{activeProfile.avatar}</span><div><strong>{activeProfile.name}</strong><span>{activeProfile.kind}</span></div><button className="switch-button" title={copy.switchProfile} onClick={() => setActiveProfile(null)}><Users size={16}/></button></div><nav>{(["discover", "library", "personal"] as const).map((group) => <div className="nav-group" key={group}><span className="nav-label">{group === "discover" ? "DISCOVER" : group === "library" ? "LIBRARY" : "PERSONAL"}</span>{nav.filter((item) => item.group === group).map((item) => { const Icon = item.icon; return <button key={item.id} className={section === item.id ? "nav-item active" : "nav-item"} onClick={() => setSection(item.id)}><Icon size={17}/><span>{item.label}</span></button>; })}</div>)}</nav><div className="sidebar-bottom"><div className="version-label">SQUIDCINEMA <span>0.1.0</span></div></div></aside><section className="main-panel"><header className="main-header"><div className="breadcrumb">SQUIDCINEMA <span>/</span> {nav.find((item) => item.id === section)?.label.toUpperCase()}</div><div className="header-actions"><button className="icon-button"><Search size={18}/></button><button className="language-button" onClick={() => setLanguage(language === "fr" ? "en" : "fr")}><Languages size={16}/>{language.toUpperCase()}</button><span className="header-avatar">{activeProfile.avatar}</span></div></header><div className="dashboard-content"><div className="welcome-row"><div><div className="eyebrow"><Sparkles size={14}/> {copy.foundation}</div><h1>{section === "home" ? `${copy.welcome}, ${activeProfile.name}.` : nav.find((item) => item.id === section)?.label}</h1><p>{copy.dashboardHint}</p></div><div className="welcome-mark"><Film size={31}/></div></div><section className="hero-panel"><div className="hero-orb"/><div className="hero-copy"><span className="hero-kicker">YOUR ENTERTAINMENT. YOUR UNIVERSE.</span><h2>{copy.libraryEmpty}</h2><p>{copy.libraryHint}</p><button className="primary-button" onClick={() => setSection("settings")}><FolderPlus size={16}/>{copy.addFolder}</button></div><div className="hero-art"><div className="art-ring ring-one"/><div className="art-ring ring-two"/><div className="art-icon"><Clapperboard size={55}/></div></div></section><div className="section-heading"><div><span className="eyebrow">SQUID SOFTWARE</span><h2>{copy.continue}</h2></div><span className="muted-tag">{copy.version}</span></div><div className="empty-library"><MonitorPlay size={25}/><span>{language === "fr" ? "Votre activité apparaîtra ici." : "Your activity will appear here."}</span></div></div></section></main>;
}

function Brand({ compact = false }: { compact?: boolean }) {
  return <div className={compact ? "brand brand-compact" : "brand"}><span className="brand-icon"><Clapperboard size={compact ? 18 : 21}/></span>{!compact && <span className="brand-wordmark">Squid<span>Cinema</span><small>BY SQUID SOFTWARE</small></span>}{compact && <span className="brand-wordmark">Squid<span>Cinema</span></span>}</div>;
}

export default App;
