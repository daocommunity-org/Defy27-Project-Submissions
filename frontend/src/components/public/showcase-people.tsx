import Link from "next/link";
import { useState } from "react";
import { getInitials, safeExternalUrl } from "@/lib/url";
import type { PublicTeamMemberDto } from "@/types/api/sponsor";
import { SponsorSocialLinks } from "./sponsor-social-links";
import styles from "./showcase-detail.module.css";

export function ShowcasePeople({
  members,
}: {
  members: PublicTeamMemberDto[];
}) {
  const [failed, setFailed] = useState<string[]>([]);
  if (!members.length) return null;
  return (
    <section>
      <h2>Team</h2>
      <ul className="space-y-5">
        {members.map((member) => {
          const avatar = safeExternalUrl(member.avatarUrl);
          return (
            <li
              key={member.userId}
              className="flex flex-wrap items-center justify-between gap-2"
            >
              <Link
                className="flex min-w-0 flex-1 items-center gap-3 hover:text-primary"
                href={`/users/${encodeURIComponent(member.userId)}`}
              >
                {avatar && !failed.includes(avatar) ? (
                  // eslint-disable-next-line @next/next/no-img-element
                  <img
                    className="size-10 shrink-0 rounded-full object-cover"
                    alt=""
                    referrerPolicy="no-referrer"
                    loading="lazy"
                    src={avatar}
                    onError={() => setFailed((prev) => [...prev, avatar])}
                  />
                ) : (
                  <span
                    aria-hidden
                    className="grid size-10 shrink-0 place-items-center rounded-full bg-primary/10 text-sm text-primary"
                  >
                    {getInitials(member.displayName)}
                  </span>
                )}
                <span>
                  {member.displayName}
                  {member.isLeader && (
                    <span className="mt-0.5 block text-xs font-normal text-muted-foreground">
                      Team lead
                    </span>
                  )}
                </span>
              </Link>
              <div
                role="group"
                aria-label={`${member.displayName} profiles`}
                className="empty:hidden"
              >
                <SponsorSocialLinks
                  urls={{
                    githubUrl: member.githubUrl,
                    linkedinUrl: member.linkedinUrl,
                  }}
                  variant="icons"
                  className={styles.socials}
                />
              </div>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
