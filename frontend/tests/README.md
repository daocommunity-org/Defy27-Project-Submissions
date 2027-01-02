# Login checks

1. Open /login signed out at 320px, 390px, 1024px and 1440px widths.
   Check that the page fits horizontally and the button label stays clear of the arrow.
2. Tab through the home link, showcase link and Google button. Check visible focus
   and a pointer cursor on hover. Expand and collapse the sign-in help with Enter.
3. Open /login?error=ACCESS_DENIED and check the message and retry button.
4. With navigation paused, activate the Google button. Verify that it keeps its
   label, shows a spinner and prevents a second activation.

## Public page checks

1. Check the homepage, directories, project, track, sponsor, profile and login
   at 320px, 375px, 768px and 1440px. Verify no horizontal page scrolling.
2. Delay event and directory responses. Confirm skeletons appear and stale
   results disappear while switching filters or pages.
3. Check the closed showcase countdown and the released showcase search,
   track filters and winner toggle. Clear the filters and check the URL.
4. Try missing project covers, sponsor logos and avatars, empty results and
   retryable errors. Verify disabled pagination and visible keyboard focus.

## Submission celebration

Run `node --test tests/submission-share.mjs` with Node 24 from the frontend.

1. Submit a complete project. Check the project name, 4.5 seconds of continuous confetti from the top and the X draft.
2. Close and resubmit twice. Confirm each time and check that the effect replays.
3. Save, refresh, or simulate a rejected request. No celebration should appear.
4. Check reduced motion, narrow screens and a single full-width Post on X action.
5. Check a description starting with a Markdown heading and a link. Verify the
   dialog and X draft use plain text.

## Participant editor

- At 320px and desktop widths, upload a logo, cover and screenshot. Check the
  upload spinner, blocked navigation, failed upload retry, caption persistence
  and confirmed removal of only the chosen image.
- Add languages and chains with Enter, comma-separated paste and blur. Expand
  optional tools, add two contracts, change networks, collapse and reopen a row.
  Cancel removal and check that both contracts remain.
- Delay or reject the sponsor request. Check the skeleton and retry. Choose two
  tracks by name, edit each application, then switch back. Check that ratings,
  feedback and links stay separate. No descriptions, prizes or IDs should show.
- Save and reload. Verify selected entries, locked projects, missing sponsor
  tracks and the limits of six screenshots, fifteen contracts and ten tracks.
