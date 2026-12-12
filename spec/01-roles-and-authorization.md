# 01 — Roles and Authorization

## 1. Platform Roles

The platform defines exactly **four** authenticated platform roles (`platform_role` enum):

| Role | Scope | Description |
|---|---|---|
| `PARTICIPANT` | Event-scoped | Allowlisted hackathon builder. Can form/join one team per event, edit their team's project draft, upload media, and submit sponsor applications. |
| `SPONSOR` | Event-scoped + Organization-assigned | Allowlisted sponsor representative. Must have at least one active `sponsor_staff` assignment to view or judge that sponsor's submitted applications. |
| `OC` | Event-scoped | Organizing Committee member. Can manage `PARTICIPANT` and `SPONSOR` allowlists, assign/unassign sponsor staff, and has read-only event-wide visibility into teams, projects, and submissions. |
| `ADMIN` | Global (Singleton) | Main platform administrator. Bootstrapped offline; manages events, tracks, sponsors, prizes, deadlines, role appointments, disqualifications, publications, awards, and audited overrides. |

### Special Classifications

- **Team Leader (`team_members.role = LEADER`):** A per-team membership attribute, **never** a fifth platform role. Only the team leader can finalize/resubmit a project, rename the team, rotate the invite code, remove members, transfer leadership, or archive an eligible team.
- **Anonymous Visitors:** Public showcase visitors are unauthenticated and hold no platform role. They may only access published showcase projections and published event metadata.

---

## 2. Authorization Matrix

| Operation | Participant Member | Participant Leader | Sponsor | OC | Admin |
|---|---|---|---|---|---|
| View own team and draft | Yes | Yes | No | Yes (event-wide) | Yes |
| Create / join / leave team | Yes | Yes (leadership rules apply) | No | No | No |
| Rename team, rotate invite, remove member, transfer leadership | No | Yes | No | No | Audited override only |
| Edit own project, upload media, apply for sponsors | Yes | Yes | No | No | Audited correction policy only |
| Finalize / resubmit project | No | Yes | No | No | No (no impersonation) |
| View final submissions | Own | Own | All eligible submitted projects (full details) + own sponsor applications | Event-wide | All |
| View sponsor feedback / rating | Own | Own | Assigned sponsor only (after release) | Event-wide | All |
| Export sponsor applications | No | No | Assigned sponsor only | Yes | Yes |
| Manage participants & operational teams | No | No | No | Yes (participant scope) | Yes |
| Manage tracks, sponsors, prize definitions, event deadlines | No | No | No | Read-only | Yes |
| Assign / unassign `SPONSOR` staff to sponsor organizations | No | No | No | Yes | Yes |
| Appoint / revoke `OC` accounts | No | No | No | No | Yes |
| Manage `PARTICIPANT` & `SPONSOR` allowlists (list, add, import, edit unbound email, revoke, restore) | No | No | No | Yes | Yes |
| Publish / unpublish showcase and award winners | No | No | No | No | Yes |
| Assign sponsor prize categories | No | No | Assigned sponsor only | No | Audited override |
| Submit sponsor judging scores | No | No | Assigned sponsor only | No | Read / audited override |
| View public showcase | Yes | Yes | Yes | Yes | Yes |

---

## 3. Privilege Boundaries & Enforcement Rules

### 3.1 Singleton Admin Rules
- Bootstrapped via offline CLI (`bootstrap-admin --email <approved-email>`) which inserts the singleton row in `admin_login_allowlist`.
- An environment variable alone **never** grants admin access; the persisted allowlist row is mandatory.
- There is no public admin registration and no API endpoint to promote another user to `ADMIN`.
- The admin cannot hold a second active `event_access` role; ambiguous access configurations are rejected.
- Admin allowlist rotation or recovery is offline-only, audited, and must revoke all existing admin sessions.

### 3.2 OC Boundaries
- Restricted to their assigned event and to `PARTICIPANT` and `SPONSOR` allowlist entries (plus assigning/unassigning `SPONSOR` staff to existing sponsor organizations).
- **Cannot** appoint/revoke `OC` or `ADMIN` accounts, modify `ADMIN` or `OC` allowlist entries, create/edit/delete sponsors, prizes, tracks, or deadlines, publish/unpublish showcase projects or awards, alter judging results, or execute team/submission overrides.

### 3.3 Sponsor Boundaries
- Must hold an active `event_access` row with `role = SPONSOR` **and** at least one active `sponsor_staff` assignment.
- Removing a sponsor user's last active `sponsor_staff` assignment immediately revokes their active sessions.
- Has a separate Sponsor Portal view to browse **all** eligible submitted projects (full project details: info, media, technologies, deployments, video, team display names/profiles, `continuationIntent`/`futurePlans`), plus view/judge applications addressed to their own sponsor organization.
- **Never** sees participant email addresses, working drafts, unsubmitted edits, or other sponsors' private applications/feedback.
- Cannot edit participant answers or appoint other sponsor staff.

### 3.4 General Enforcement Rules
- **Deny by Default:** Every protected endpoint runs central authentication/session middleware followed by resource-level ownership/scope checks inside the service layer.
- **No Trust in Client Input:** Never derive authorization from frontend navigation state, client-supplied user IDs, or cached session claims.
- **Re-verification in Write Transactions:** Protected writes re-verify allowlist status, role, and event/team/sponsor scope inside the database transaction after acquiring row locks (`event_access` locked before resource rows) to prevent races with concurrent revocation.
- **IDOR Prevention:** Cross-tenant or cross-team resource requests return `403 Forbidden` or `404 Not Found` (returning `404` when resource existence should be concealed).
- **Mandatory Audit Logging:** All privileged actions (role changes, allowlist edits, staff assignments, team overrides, deadline changes, disqualifications, publications, awards, and exports) must write an append-only `audit_logs` entry with actor, target, reason, and redacted metadata.
