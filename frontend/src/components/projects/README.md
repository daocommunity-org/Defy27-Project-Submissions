# Participant submission

The wizard builds the celebration from the successful submit response. Saving,
opening an existing submission and failed requests never trigger confetti.
The review step keeps confirmation and success in the same dialog. Closing it
clears the success state so the next submission requires confirmation again.

The success dialog shows the submitted name and a short description.
Fresh confetti falls from the top for 4.5 seconds, then the last pieces drift offscreen. Post on X opens an editable draft.

## Editing the project

The wizard pauses navigation and saving while an image uploads. Media previews
use the shared image conversion and upload hook. The last saved image remains
available after a failed replacement. The entry rows keep contract details and
sponsor applications in the draft when collapsed.
