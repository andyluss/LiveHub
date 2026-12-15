import { formatDate } from "./api";
import type { ChromeBookmarkScanReport } from "./api";

function topFolders(report: ChromeBookmarkScanReport) {
  return report.profiles.flatMap((profile) =>
    [...profile.folder_list]
      .sort((a, b) => b.count - a.count)
      .slice(0, 6)
      .map((folder) => ({ ...folder, profile: profile.profile })),
  );
}

export default function ChromeBookmarkReport({
  report,
}: {
  report: ChromeBookmarkScanReport;
}) {
  const folders = topFolders(report);
  return (
    <div className="plugin-report">
      <div className="plugin-summary-grid">
        <div>
          <strong>{report.total_bookmarks}</strong>
          <span>书签</span>
        </div>
        <div>
          <strong>{report.profiles.length}</strong>
          <span>profile</span>
        </div>
        <div>
          <strong>{report.unique_urls}</strong>
          <span>唯一 URL</span>
        </div>
        <div>
          <strong>{report.duplicate_url_groups}</strong>
          <span>重复 URL 组</span>
        </div>
        <div>
          <strong>{report.total_folders}</strong>
          <span>文件夹</span>
        </div>
      </div>

      <p className="hint">
        扫描时间：{formatDate(report.scanned_at)} · 来源：{report.root}
      </p>

      <div className="plugin-section">
        <h4>Profiles</h4>
        <div className="plugin-profile-grid">
          {report.profiles.map((profile) => (
            <article key={profile.profile} className="plugin-profile-card">
              <strong>{profile.display_name || profile.profile}</strong>
              <small>{profile.profile}</small>
              <p>
                {profile.bookmarks} 书签 · {profile.folders} 文件夹 ·{' '}
                {profile.duplicate_url_groups} 重复组
              </p>
              {Object.keys(profile.roots).length > 0 ? (
                <p className="hint">
                  {Object.entries(profile.roots)
                    .map(([root, count]) => `${root} ${count}`)
                    .join(' · ')}
                </p>
              ) : null}
              {profile.warnings.length > 0 ? (
                <p className="plugin-warning">{profile.warnings.length} 条警告</p>
              ) : null}
            </article>
          ))}
        </div>
      </div>

      {report.profile_inventory.some((profile) => !profile.included) ? (
        <div className="plugin-section">
          <h4>Profile 检测</h4>
          <ul className="plugin-warning-list">
            {report.profile_inventory
              .filter((profile) => !profile.included)
              .map((profile) => (
                <li key={profile.profile}>
                  {profile.display_name ? `${profile.display_name} (${profile.profile})` : profile.profile}：
                  {profile.status === "no_bookmarks_file"
                    ? "目录存在但没有 Bookmarks 文件（空 profile、Guest 或尚未落盘）"
                    : profile.status === "missing_directory"
                      ? "Local State 中有记录，但目录不存在"
                      : profile.warnings.join("；")}
                </li>
              ))}
          </ul>
        </div>
      ) : null}

      {folders.length > 0 ? (
        <div className="plugin-section">
          <h4>文件夹（按书签数）</h4>
          <div className="plugin-chip-list">
            {folders.map((folder) => (
              <span key={`${folder.profile}-${folder.path.join('/')}`} className="plugin-chip">
                {folder.profile} / {folder.path.join(' / ')} · {folder.count}
              </span>
            ))}
          </div>
        </div>
      ) : null}

      <div className="plugin-section">
        <h4>协议分布</h4>
        <div className="plugin-chip-list">
          {Object.entries(report.protocols).map(([protocol, count]) => (
            <span key={protocol} className="plugin-chip">
              {protocol} · {count}
            </span>
          ))}
        </div>
        {report.flagged_protocols.length > 0 ? (
          <p className="plugin-warning">
            需要关注：{report.flagged_protocols.join('、')}（不会自动打开或执行）
          </p>
        ) : null}
      </div>

      {report.duplicate_groups.length > 0 ? (
        <div className="plugin-section">
          <h4>重复 URL</h4>
          <ul className="plugin-duplicate-list">
            {report.duplicate_groups.slice(0, 10).map((group) => (
              <li key={group.url}>
                <code>{group.url}</code>
                <span>
                  ×{group.count} · {group.profiles.join('、')}
                </span>
              </li>
            ))}
          </ul>
        </div>
      ) : null}

      {report.warnings.length > 0 ? (
        <div className="plugin-section">
          <h4>警告</h4>
          <ul className="plugin-warning-list">
            {report.warnings.map((warning) => (
              <li key={warning}>{warning}</li>
            ))}
          </ul>
        </div>
      ) : null}
    </div>
  );
}
