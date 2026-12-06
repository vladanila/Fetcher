import { useState } from "react";
import { AlertTriangle, Check, Clapperboard, Download, ExternalLink, Loader2, Search } from "lucide-react";
import { api } from "../lib/api";
import { formatBytes, formatRelativeAge, parseMediaBadges } from "../lib/format";
import type {
  MediaCategory,
  SearchResponse,
  SearchResult,
  SearchSortKey,
} from "../types/fetcher";

export interface SearchViewState {
  query: string;
  category: MediaCategory;
  sort: SearchSortKey;
  sourceFilter: string | null;
  response: SearchResponse | null;
}

interface SearchViewProps {
  state: SearchViewState;
  onChangeState: (next: SearchViewState) => void;
  addedHashes: Set<string>;
  warnUnsafeSources: boolean;
  onAddMagnet: (magnet: string, category: MediaCategory) => void;
  onNotice: (msg: string) => void;
}

export function SearchView({
  state,
  onChangeState,
  addedHashes,
  warnUnsafeSources,
  onAddMagnet,
  onNotice,
}: SearchViewProps) {
  const { query, category, sort, sourceFilter, response } = state;
  const [loading, setLoading] = useState(false);
  const [resolvingKey, setResolvingKey] = useState<string | null>(null);

  const patchState = (partial: Partial<SearchViewState>) => {
    onChangeState({ ...state, ...partial });
  };

  const runSearch = async (e?: React.FormEvent) => {
    e?.preventDefault();
    const q = query.trim();
    if (q.length < 2) {
      onNotice("Type at least 2 characters to search.");
      return;
    }
    setLoading(true);
    patchState({ sourceFilter: null });
    try {
      const res = await api.searchTorrents(q, category, sort);
      onChangeState({ ...state, sourceFilter: null, response: res });
    } catch (err) {
      onNotice(String(err));
    } finally {
      setLoading(false);
    }
  };

  const handleAddResult = async (item: SearchResult) => {
    if (item.magnet) {
      onAddMagnet(item.magnet, item.category);
      return;
    }
    setResolvingKey(item.infoHash);
    try {
      const resolved = await api.resolveSearchMagnet(item);
      if (resolved.magnet) {
        onAddMagnet(resolved.magnet, resolved.category);
      } else {
        onNotice("Could not find a magnet link for this release.");
      }
    } catch (err) {
      onNotice(String(err));
    } finally {
      setResolvingKey(null);
    }
  };

  const visibleResults = (response?.results ?? [])
    .filter((r) => !sourceFilter || r.sources.includes(sourceFilter))
    .slice()
    .sort((a, b) => {
      if (sort === "seeders") return (b.seeders ?? -1) - (a.seeders ?? -1);
      if (sort === "newest") return (b.publishedAt ?? 0) - (a.publishedAt ?? 0) || (b.seeders ?? -1) - (a.seeders ?? -1);
      if (sort === "size") return (b.sizeBytes ?? 0) - (a.sizeBytes ?? 0);
      if (sort === "name") return a.name.localeCompare(b.name);
      const tokens = query.trim().toLowerCase().split(/\s+/).filter((t) => t.length > 1);
      const miss = (n: string) => {
        const low = n.toLowerCase();
        return tokens.filter((t) => !low.includes(t)).length;
      };
      return miss(a.name) - miss(b.name) || (b.seeders ?? -1) - (a.seeders ?? -1);
    });

  return (
    <div>
      <form className="search-banner" onSubmit={(e) => void runSearch(e)}>
        <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
          <div className="search-field" style={{ flex: 1 }}>
            <Search size={15} className="search-icon" />
            <input
              type="text"
              className="input search-input-lg"
              placeholder="Search movies, TV shows, or anime (e.g. Severance S02E01, Dune 2024, Frieren)"
              autoFocus
              value={query}
              onChange={(e) => patchState({ query: e.target.value })}
            />
          </div>
          <button
            type="submit"
            className="btn btn-primary"
            style={{ height: 38, padding: "0 18px" }}
            disabled={loading}
          >
            {loading ? <Loader2 size={15} className="spin" /> : <Search size={15} />}
            <span>{loading ? "Searching…" : "Search"}</span>
          </button>
        </div>

        <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 10, flexWrap: "wrap" }}>
          <div className="segmented">
            {([
              { id: "all", label: "All Media" },
              { id: "movies", label: "Movies" },
              { id: "tv", label: "TV Shows" },
              { id: "anime", label: "Anime" },
            ] as const).map((c) => (
              <button
                key={c.id}
                type="button"
                className={category === c.id ? "active" : ""}
                onClick={() => patchState({ category: c.id })}
              >
                {c.label}
              </button>
            ))}
          </div>

          <select
            className="input"
            style={{ height: 28, fontSize: 12 }}
            value={sort}
            onChange={(e) => patchState({ sort: e.target.value as SearchSortKey })}
            aria-label="Sort search results"
          >
            <option value="best">Best Match</option>
            <option value="seeders">Most Seeders</option>
            <option value="newest">Newest</option>
            <option value="size">Largest Size</option>
            <option value="name">Name</option>
          </select>
        </div>

        {response && response.sources.length > 0 && (
          <div className="source-strip">
            <button
              type="button"
              className={`source-chip ${sourceFilter === null ? "selected" : ""}`}
              onClick={() => patchState({ sourceFilter: null })}
            >
              All sources ({response.results.length})
            </button>
            {response.sources.map((s) => (
              <button
                key={s.providerId}
                type="button"
                className={`source-chip ${sourceFilter === s.providerId ? "selected" : ""}`}
                onClick={() =>
                  patchState({ sourceFilter: sourceFilter === s.providerId ? null : s.providerId })
                }
                title={s.message || `${s.name}: ${s.count} results in ${s.ms}ms`}
              >
                <span className={`source-dot ${s.state}`} />
                <span>{s.name}</span>
                <span className="tabular">{s.count}</span>
              </button>
            ))}
          </div>
        )}
      </form>

      {!response && !loading && (
        <div className="empty-state">
          <div className="empty-icon">
            <Clapperboard size={24} />
          </div>
          <div className="empty-title">Search Movies, TV &amp; Anime</div>
          <div className="empty-sub">
            Queries YTS, EZTV, ShowRSS, Nyaa, SubsPlease, AnimeTosho, Knaben, and more in parallel and merges duplicates automatically.
          </div>
        </div>
      )}

      {response && visibleResults.length === 0 && !loading && (
        <div className="empty-state" style={{ padding: "48px 16px" }}>
          <div className="empty-title">No results found</div>
          <div className="empty-sub">
            Try different keywords or check which sources are enabled in Settings.
          </div>
        </div>
      )}

      <div>
        {visibleResults.map((item) => {
          const badges = parseMediaBadges(item.name);
          const alreadyAdded = addedHashes.has(item.infoHash.toLowerCase());
          const busy = resolvingKey === item.infoHash;
          const risky =
            warnUnsafeSources &&
            item.sources.length > 0 &&
            item.sources.every(
              (id) =>
                id === "tpb" ||
                id === "x1337" ||
                id === "limetorrents" ||
                id === "therarbg" ||
                id === "torrentdownload" ||
                id === "torrentdownloads" ||
                id === "bitsearch",
            );

          return (
            <div key={`${item.providerId}:${item.infoHash}`} className="result-row">
              <div style={{ flex: 1, minWidth: 0 }}>
                <div className="result-title">{item.name}</div>
                <div className="result-meta">
                  <span className="tag-pill accent">
                    {item.category === "anime"
                      ? "Anime"
                      : item.category === "tv"
                        ? "TV"
                        : "Movie"}
                  </span>
                  {badges.group && <span className="tag-pill">{badges.group}</span>}
                  {badges.episode && <span className="tag-pill">{badges.episode}</span>}
                  {badges.resolution && <span className="tag-pill">{badges.resolution}</span>}
                  {badges.codec && <span className="tag-pill">{badges.codec}</span>}
                  {badges.source && <span className="tag-pill">{badges.source}</span>}
                  {badges.audio && <span className="tag-pill">{badges.audio}</span>}
                  {risky && (
                    <span className="tag-pill orange" title="Verify files before opening">
                      <AlertTriangle size={10} style={{ marginRight: 3, verticalAlign: "middle" }} />
                      Check files
                    </span>
                  )}
                  <span>· {formatBytes(item.sizeBytes)}</span>
                  {item.seeders != null && (
                    <span className="tone-green" style={{ fontWeight: 600 }}>
                      · {item.seeders} seeds
                    </span>
                  )}
                  {item.leechers != null && <span>· {item.leechers} leechers</span>}
                  <span>· {formatRelativeAge(item.publishedAt)}</span>
                  <span>· {item.sources.join(", ")}</span>
                </div>
              </div>

              <div style={{ display: "flex", alignItems: "center", gap: 6, flexShrink: 0 }}>
                {item.detailUrl && (
                  <button
                    type="button"
                    className="icon-btn"
                    title="View release page"
                    aria-label={`View ${item.name} details`}
                    onClick={() =>
                      void api.openInSystem(item.detailUrl!).catch((err) => onNotice(String(err)))
                    }
                  >
                    <ExternalLink size={14} />
                  </button>
                )}
                <button
                  type="button"
                  className={`btn ${alreadyAdded ? "" : "btn-primary"}`}
                  disabled={alreadyAdded || busy}
                  onClick={() => void handleAddResult(item)}
                >
                  {busy ? (
                    <Loader2 size={14} className="spin" />
                  ) : alreadyAdded ? (
                    <Check size={14} />
                  ) : (
                    <Download size={14} />
                  )}
                  <span>{alreadyAdded ? "Added" : busy ? "Resolving…" : "Get"}</span>
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
