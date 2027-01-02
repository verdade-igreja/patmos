# Patmos operator window, English.
# Ids match pt-BR.ftl.

app-title = Patmos
output-title = Patmos — Output

size-pixels = { $width }×{ $height }

step-heading = { $n }. { $name }
instrumental = Instrumental
section-default-name = Section { $n }

live = On air · { $size }
nothing-live = Off air
previous = ← Previous
next = Next →
black = Black (B)
auto = Auto
slide-duration = { $seconds } s
song-graph = Song graph

badge-black = Black
badge-clear-text = No text
badge-clear-background = No background
list-joiner = {" · "}

background-too-large = The background picture { $path } is too large ({ $width }×{ $height }). Use one up to 8192 px on a side.
background-error = The background picture { $path } could not be opened. Choose another one in Backgrounds.

startup-locked = Patmos is already open
startup-no-data-dir = Could not find a folder for the library.
startup-error = Patmos could not open the library. Nothing was deleted. Close it, restart the computer and open it again; if it happens again, send the log file to whoever looks after this computer.
startup-library = Patmos could not open the library.
startup-window = Patmos could not open its window. The cause may be this computer's graphics card.
startup-newer = A newer version of Patmos saved this library. Install the newest version. Nothing was changed.
startup-damaged = The library file is damaged. Nothing was erased. Copies made before an update, if any, are in the same folder; their names end in ".before-" and a number.
startup-log = The details are in the file { $path }

event-default-name = { $weekday ->
    [sun] Sunday
    [mon] Monday
    [tue] Tuesday
    [wed] Wednesday
    [thu] Thursday
    [fri] Friday
    [sat] Saturday
   *[other] { $weekday }
}, { $day }/{ $month }
event-date = { $day }/{ $month }/{ $year }

run-order = Run order
library = Library
library-search = Search the whole library
library-empty = No songs in the library. Click Import folder….
library-no-match = No songs found.
lib-no-match = Nothing found.
find-under-sheet = Close the open window to search for songs.
no-lyrics = no lyrics

run-meta-count = { $count } items
import-folder = Import folder…
slide-too-long = Too much text for one slide
on-air-edit = On air: changes on the church screen
on-air-held = On air: changes when you press Done
on-air-hold = Change only when I am done
notice-count = 1 of { $total }
notice-no-slides = This song has no slides to show.
notice-one-screen = No projector found. Plug in the cable: Patmos notices on its own.
notice-new-screen = A new screen was connected.
notice-use-church-screen = Use as church screen
projector-disconnected = Projector disconnected
notice-song = Could not open the song.
notice-video-open-failed = Could not open { $name }.

import-report-title = Import
import-new = { $count ->
    [0] No new songs
    [1] 1 new song
   *[other] { $count } new songs
}
import-replaced = { $count } replaced
import-had = { $count } already in the library
import-problems = { $count ->
    [1] 1 with a problem
   *[other] { $count } with a problem
}
import-problem-empty = { $file }: the file is empty.
import-problem-title = { $file }: the title is missing.
import-problem-line = { $file }: line { $line } could not be understood.
import-problem-large = { $file }: too large to be lyrics.
import-problem-unreadable = { $file }: the file could not be read.
import-open-new = Open in New song
import-close = Close
import-unreadable = That folder could not be read. Check that it is still there and try again.

cancel = Cancel

export-song = Export…
delete-song = Delete song
song-file-filter = Text
notice-exported = Exported to { $file }
notice-export-failed = The song could not be exported. Choose another folder and try again.

delete-song-title = Delete song
delete-song-body = Delete "{ $title }"? It leaves the library and every run order.
delete-song-on-air = It is on air. Deleting it blanks the church screen.
delete-confirm = Delete

close-live-title = Close Patmos?
close-live-body = Something is on air. Closing Patmos blanks the church screen.
close-live-yes = Close Patmos
close-live-no = Stay in Patmos

recovery-event-gone = The saved event is gone. A new event was created for today.
recovery-item-gone = The item on air is no longer in the run order.
recovery-song-unreadable = Could not open the saved song.
recovery-empty-arrangement = The saved arrangement has no slides.
recovery-open-gone = The item that was open is no longer there.
recovery-slide-gone = The slide that was open is no longer there.
recovery-draft-lost = Your unsaved draft could not be restored.
crash-back =
    Patmos closed unexpectedly
    On air: { $name }, slide { $slide }
crash-back-item =
    Patmos closed unexpectedly
    On air: { $name }
crash-back-action = Back on air

save = Save
discard-confirm = Discard
song-error-empty-title = Give the song a title.
song-error-bad-title = The title cannot start or end with whitespace, or contain a line break.
song-error-bad-artist = The artist cannot start or end with whitespace, or contain a line break.
song-error-bad-key = The key cannot start or end with whitespace, or contain a line break.
song-error-bad-section-name = The name of section { $section } cannot start or end with whitespace, or contain a line break.
song-error-bad-extra-name = The header "{ $name }" cannot be used.
song-error-bad-extra-value = The value of header { $index } cannot start or end with whitespace, or contain a line break.
song-error-bad-label = The label "{ $label }" must be 1–8 letters or digits.
song-error-duplicate-label = The label "{ $label }" is already used.
song-error-bad-line = Line { $line } of section { $section } cannot be saved.
song-error-missing-section = The arrangement names a section that does not exist.
song-error-arrangement-without-sections = The arrangement has steps, but the song has no sections.
unsynced = not sent
notice-slide-edit = Could not save the slide.

media = Media
media-empty = No media. Drop images or videos here.
media-delete = Delete
media-delete-title = Delete media
media-delete-body = Delete "{ $name }"? The file leaves the media folder.
media-delete-uses =
    { $count ->
        [0] No run-order item uses this media.
        [1] 1 run-order item uses this media and will be removed.
       *[other] { $count } run-order items use this media and will be removed.
    }
media-drop = Drop to import
drop-root = Drop on the run order
drop-deck = Drop on this deck
drop-deck-video = Drop images on this deck. A video stays out.
media-file-filter = Media
video-play = Play
video-bar-play = Play
video-pause = Pause
video-restart = Restart
video-seek = Position
record-row-menu = Line options
video-end = When it ends
video-end-background = Return to the background
video-end-loop = Repeat
video-end-hold = Hold the last frame
video-end-line-background = At the end: back to the background
video-end-line-loop = At the end: repeats
video-end-line-hold = At the end: holds the last frame
run-item-video = Video
run-item-deck = Deck
run-item-image = Image
run-item-announcement = Announcement
import-running = Importing…
import-progress = Importing { $at } of { $total }: { $name }
import-cancelled = Import stopped: { $done } of { $total } came in.
import-cancel = Cancel
import-stopped = Files cannot be imported now. Restart Patmos.
import-other-event = The imported files are in the library. They were not added, because another run order is open.
notice-media-import = { $file } could not be imported. { $why }
notice-presentation = Export it as a PDF from PowerPoint or Google Slides and open the PDF here.
notice-pdf-password = This PDF has a password. Save a copy without one and open that copy.
notice-pdf-broken = { $file } could not be opened. The PDF seems damaged: export it again and try once more.
notice-media-unsupported = Patmos does not open { $ext }. Export it as JPG or PNG.
deck-pick-files = Choose images…
deck-pick-folder = Choose folder…
deck-file-filter = Images
deck-skipped =
    { $count ->
        [1] 1 file was not an image and was skipped.
       *[other] { $count } files were not images and were skipped.
    }
deck-none = No images to put in a deck.
deck-rename = Rename
deck-rename-title = Rename deck
deck-interval = Time per image (auto mode)
deck-interval-off = Off
deck-interval-other = Other…
deck-interval-title = Time per image
deck-interval-hint = Seconds
deck-interval-invalid = Use a time from 0.3 s to 120 s.
deck-loop = Repeat at the end
deck-remove-image = Delete image
deck-add-images = Add images
deck-fit = Fit
deck-fit-all = { $count ->
    [1] The only image
   *[other] All { $count } images
}
deck-fit-selected = { $count ->
    [1] 1 selected image
   *[other] { $count } selected images
}
deck-fit-images = { $count ->
    [1] Fit image
   *[other] Fit { $count } images
}
deck-fit-run = Fit all the images
deck-fit-mixed = Mixed
deck-edit = Edit
deck-duplicate = Duplicate
deck-delete = Delete
deck-image-removed = Image deleted
deck-deleted = { $name } left the library
deck-shared = This deck is also in another run order
deck-only-here = Only in this run order

templates = Text looks
template-duplicate = Duplicate
template-delete = Delete
template-name = Name
template-new-name = New text look
template-font = Font
template-font-sans = Sans
template-font-serif = Serif
template-font-display = Display
template-bold = Bold
template-uppercase = Uppercase
template-size = Size
template-wrap = Characters per line
template-color = Text colour
template-emphasis = Emphasis
template-outline = Outline
template-outline-width = Outline width
template-outline-color = Outline colour
template-shadow = Shadow
template-shadow-x = Shadow X
template-shadow-y = Shadow Y
template-shadow-blur = Blur
template-shadow-color = Shadow colour
template-position = Position
template-position-top = Top
template-position-middle = Middle
template-position-bottom = Bottom
template-align = Align
template-align-left = Left
template-align-center = Center
template-align-right = Right
template-line-height = Line height
template-max-lines = Lines per slide
template-background = Background
template-background-none = None
template-background-missing = Missing
template-dim = Dim
template-sample-short = **Grace** and *peace* from ==God==

template-keep-editing = Keep editing
template-group-text = Text
template-group-colors = Colours
template-group-position = Position
template-group-background = Background
template-edge-left = Left
template-edge-right = Right
template-edge-top = Top
template-edge-bottom = Bottom
template-value-percent = { $n }%
template-value-of-font = { $n }% of the font
template-value-line = { $n }×
template-sample-line-1 = May the **grace** of the Lord Jesus Christ
template-sample-line-2 = and the *love* of God and the ==fellowship==
template-sample-line-3 = of the Holy Spirit be with you always
template-sample-line-4 = and the peace of Christ remain with you
template-delete-title = Delete text look
template-delete-body = Delete "{ $name }"? It leaves the library. Events and items that used it no longer point at it.
template-discard-title = Discard unsaved changes?
template-discard-body = The text look stays as it was last saved.
template-discard-new-body = This text look will not be saved.
template-error-name = The name must be 1–40 characters, with no spaces at the ends and no line break.
template-error-duplicate = A text look named "{ $name }" already exists.
template-error-font = Choose a font.
template-error-bold = Bold must be on or off.
template-error-uppercase = Uppercase must be on or off.
template-error-size = Size must be between 0.02 and 0.3.
template-error-wrap = Characters per line must be between 10 and 200.
template-error-color = The text colour is not valid.
template-error-emphasis = The emphasis colour is not valid.
template-error-outline = Outline width must be between 0 and 0.2.
template-error-shadow = Shadow offset must be between −0.2 and 0.2, and blur between 0 and 0.5.
template-error-position = Choose a position.
template-error-align = Choose an alignment.
template-error-margins = Each margin must be between 0 and 0.4, and the two opposite margins must add up to less than 0.8.
template-error-line-height = Line height must be between 0.8 and 2.5.
template-error-max-lines = Lines per slide must be between 1 and 12.
template-error-background = The background is not valid.
template-error-dim = Dim must be between 0 and 0.9.
template-error-syntax = The text look's text is not valid.


format-bold-tip = Bold (Ctrl+B)
format-italic-tip = Italic (Ctrl+I)
format-emphasis-tip = Emphasis (Ctrl+E)

record-timings = Record timings
record-mark = Mark the line
record-start = Start
record-undo = Undo
record-finish = Finish
record-missing = Only what's missing
record-all = All
record-occurrence = Re-record this occurrence
record-next = after:
record-left = { $time } left
record-done = Timings recorded

remote = Control from a phone
remote-paired = Phones
remote-none = No phone connected yet
remote-revoke = Disconnect
remote-seen-never = never connected
remote-seen-seconds = { $n } s ago
remote-seen-minutes = { $n } min ago
remote-seen-hours = { $n } h ago
remote-no-lan = No address on this network (port { $port })
remote-bind-failed = The remote did not open. Close other programs that use the network and try again.
remote-connected = connected
remote-joined = { $name } joined.
remote-aim = Point the phone camera here. Both need to be on the same Wi-Fi.
remote-help = Not working?
remote-help-wifi = Check the phone's Wi-Fi. A guest network usually blocks this.
remote-help-type = Or type this in the phone's browser:
remote-help-other = Or try another address and point the camera again:
remote-no-network = This computer is not on a network. Connect it to the same Wi-Fi as the phone.

obs = OBS
obs-generate = Generate OBS link
obs-new-link = New link
obs-off = The link uses the same connection as the phone control, which is off.
obs-turn-on = Turn on
obs-copy = Copy
obs-keep = The current link still works. New link shows the address and stops the previous one.
obs-lyrics = Lyrics
obs-media = Media
obs-card-lyrics = Show the lyrics on the stream
obs-step-1 = 1. In OBS, under Sources, click + and choose Browser.
obs-step-2 = 2. Paste the link in the URL field.
obs-step-3 = 3. Use width 1920 and height 1080.
obs-other = Other address
obs-connect = Switch scenes when a video plays
obs-host = Host
obs-port = Port
obs-password = Password
obs-password-note = A password for the local network. It is stored on this computer.
obs-ws-hint = In OBS: Tools → WebSocket Server Settings
obs-status-off = Off
obs-status-connecting = Connecting…
obs-status-connected = Connected to OBS { $version }
obs-status-wrong-password = Wrong password: check Tools → WebSocket Server Settings.
obs-status-not-found = Not found: open OBS and check the address.
obs-status-timeout = No answer: check the address and that OBS is on the same network.
obs-status-other = Could not connect to OBS. Check that it is open and that the address is right.
obs-media-input = Video source
obs-scene-during = Scene during video
obs-scene-after = Scene after video
obs-scene-off = Off
obs-test = Test
obs-source-missing = Source not found ({ $name })

sound = Sound
sound-device = Output
sound-default = System default
sound-mute = Mute
sound-devices-loading = Looking up devices…

shell-editor = Editor
viewer-volume = Volume
viewer-image-remove = Take off air
encaixe-fill = Fill
encaixe-fit = Fit
encaixe-stretch = Stretch
encaixe-original = Original
live-monitor-tag = ON AIR
tally-projection-off = Projection off
monitor-program = Program
monitor-program-only = Program · only here
live-outside = Outside the run order · { $title }
monitor-next = Next
monitor-background = Background: { $name }
monitor-auto-running = Auto · { $time }
monitor-auto-waiting = Auto waiting · press →
monitor-frozen = Frozen · F5
projection-off = Projector off · F7
projection-turn-off = Turn the projection off and free the screen · F7
projection-turn-on = Turn the projection on · F7
playlist-builtin = Backgrounds
bg-heading = Backgrounds
bg-search = Search
bg-search-all = Search backgrounds
bg-search-none = No backgrounds found.
bg-colour = Colour
bg-colour-blue = Blue
bg-colour-green = Green
bg-colour-yellow = Yellow
bg-colour-orange = Orange
bg-colour-red = Red
bg-colour-purple = Purple
bg-colour-white = White
bg-colour-black = Black
bg-colour-grey = Grey
bg-expand = Expand backgrounds
bg-filter-images = Images
bg-filter-videos = Videos
bg-filter-made = Made here
bg-sort = Order
bg-sort-name = By name
bg-sort-colour = By colour
bg-colour-only = Only one colour
bg-rows-label = Rows
bg-more = More options
bg-tile-menu = Background options
bg-new-look = New background
bg-rows = { $count ->
    [1] 1 row
   *[other] { $count } rows
}
bg-rows-up = Previous row
bg-rows-down = Next row
bg-position = Background position
bg-empty = No backgrounds in this collection.
bg-empty-made = No backgrounds made in Patmos in this collection.
bg-empty-images = No images in this collection.
bg-empty-videos = No videos in this collection.
bg-menu-use = Use in the whole run order
bg-menu-use-song = Use only in { $name }
bg-use-run = Use the run order's
bg-goes-run = Background of the whole run order
bg-goes-run-short = Whole run order
bg-goes-song = Background of { $name } only
bg-goes-song-short = This song only
bg-goes-choosing = Choose a background for this run order
bg-goes-choosing-song = Choose this song's background
lib-song-background = Background of this song…
lib-song-no-background = No background of its own
bg-tile-own = This song's
bg-tile-run = Run order
bg-tile-hidden = { $name } · hidden
bg-menu-remove = Remove background
bg-preview = Preview
bg-preview-opening = Opening the video…
bg-preview-sample = Great is the Lord and most worthy of praise
bg-preview-failed = Could not open the video { $name }.

cmd-auto = Auto
view-panel = Run order
view-live = Program
panel-minimize = Minimize
panel-open = Open
view-preview = Preview
view-graph = Graph
view-projection = Projection
menubar-run = Run order
menubar-library = Library
menubar-songs = Songs
menubar-slides = Slides
menubar-media = Media
menubar-announce = Announcements
menubar-settings = Settings
menubar-view = View
menubar-menu = Menu
menubar-run-new = Run orders
menubar-run-models = Run-order templates
shortcut-search = Search
tip-search = Search everything: songs, backgrounds, slides, run orders and settings
shortcut-reset = Clear all
shortcut-hide-text = Hide text
shortcut-show-text = Show text
shortcut-hide-all = Black
shortcut-show-all = Black off
shortcut-clear-bg = Hide background
shortcut-freeze = Freeze
shortcut-unfreeze = Unfreeze
shortcut-stop-ann = Stop announcements
step-previous = Previous
step-next = Next
centre-one-click = One click puts it on air
centre-hint-double = A double click puts it on air. With the keyboard: the first Enter selects, the second puts it on air.
centre-hint-single = One click or Enter puts it on air.
centre-nothing = Nothing open
centre-nothing-body = Click an item in the run order to open it here.
centre-item-menu = Item options

floating-close = Close
floating-placeholder = Under construction.
floating-event-new = Run orders
floating-event-open = Run orders
floating-event-types = Run-order templates
floating-church-events = Event
floating-songs = Songs
floating-slides = Slides
floating-media = Media
floating-templates = Text look
floating-connections = Connections
floating-settings = Settings
floating-phone = Phone
floating-obs = OBS
floating-sound = Sound
floating-output = Output screen
floating-language = Language
language-restart = Used the next time Patmos opens.
floating-updates = Updates
floating-plugins = Animated background
floating-emet = Emet
emet-intro = Connect Patmos to Emet to bring in the services, the lyrics and the media.
emet-address = Emet address
emet-address-help = Whoever runs Emet knows the address.
emet-address-hint = https://emet.verdadeigreja.com
emet-key = Access key
emet-key-help = In Emet: Profile > Access keys. The key already says which church.
emet-key-hint = Paste the key here
emet-connect = Connect
emet-connecting = Connecting…
emet-connected = Connected to { $church }
emet-reads-only = Patmos only reads from Emet.
emet-disconnect = Disconnect
emet-none = No services in Emet in the coming weeks.
emet-in-roteiros = The coming services show in Run orders, to make the run order.
emet-row = From Emet
emet-row-loading = Looking for the services in Emet…
emet-row-lyrics = Bring all the lyrics
emet-row-retry = Try again
emet-offline = No connection to Emet. This is the last list.
emet-card-brought = already in Patmos · { $when }
emet-card-hint = Brings the songs into the run order; the media goes to the library.
emet-update = Update
emet-update-now = Update now
emet-planning = Checking what changed in Emet…
emet-plan-title = What will change
emet-plan-add = Added to the run order: { $names }
emet-plan-lyrics = Lyrics that change: { $names }
emet-plan-kept = Changed on both sides (the Patmos lyrics stay): { $names }
emet-plan-left = Left the service in Emet (they stay in the run order): { $names }
emet-plan-none = No new song and no changed lyrics.
emet-plan-media =
    { $count ->
        [0] The service has no media files.
        [one] 1 media file of the service goes to the library.
       *[other] { $count } media files of the service go to the library.
    }
emet-plan-locked = The run order is locked: the new songs do not go in.
emet-plan-live = { $name } is on air: the text on the wall changes.
emet-compare = Compare lyrics
emet-run-ready = Run order ready: { $name }
emet-step-lyrics = Downloading the lyrics…
emet-step-media = Downloading the media… { $n } of { $total }
emet-step-plan = Building the run order…
emet-refused = Emet did not accept this key. Ask whoever runs Emet for a new one.
emet-network = No connection to Emet. Check the internet and try again.
emet-malformed = Emet answered something Patmos did not understand. Tell whoever runs Emet.
emet-too-large = A file is larger than Patmos keeps. Tell whoever runs Emet.
emet-insecure = The address must start with https://.
emet-gone = That service is no longer in Emet. Choose another.
emet-last-today = Last time: today at { $time }.
emet-last-day = Last time: { $day } at { $time }.
emet-use-done =
    Done: { $items ->
        [1] 1 song on the service's run order
       *[other] { $items } songs on the service's run order
    }, { $lyrics ->
        [1] 1 lyric
       *[other] { $lyrics } lyrics
    } and { $media ->
        [1] 1 media file in the library
       *[other] { $media } media files in the library
    }.
emet-use-done-failed =
    Done: { $items ->
        [1] 1 song on the service's run order
       *[other] { $items } songs on the service's run order
    }, { $lyrics ->
        [1] 1 lyric
       *[other] { $lyrics } lyrics
    } and { $media ->
        [1] 1 media file in the library
       *[other] { $media } media files in the library
    }. { $failed ->
        [1] 1 did not come.
       *[other] { $failed } did not come.
    }
emet-lyrics-done =
    { $added ->
        [1] 1 new
       *[other] { $added } new
    }, { $updated ->
        [1] 1 updated
       *[other] { $updated } updated
    }, { $unchanged ->
        [1] 1 already current
       *[other] { $unchanged } already current
    }, { $failed ->
        [1] 1 skipped
       *[other] { $failed } skipped
    }.
emet-kept-both =
    { $count ->
        [1] 1 lyric changed on both sides
       *[other] { $count } lyrics changed on both sides
    }
fundo-live = On air behind the lyrics: { $name }
fundo-off = Off. Click a background to use it behind the lyrics.
fundo-turn-off = Turn off
fundo-help = A video or image in the service comes first, and F4 hides the background.
fundo-only-favorites = Favourites only
fundo-all = All
fundo-new = New background…
fundo-new-name = New background
fundo-live-pill = On air
fundo-more = More
fundo-field = Field colour
fundo-light = Light colour
fundo-light2 = Light 2
fundo-light3 = Light 3
fundo-schemes = Colour schemes
fundo-hex = Hex
fundo-picker-shade = Shade
fundo-picker-hue = Hue
fundo-other = Other…
fundo-other-title = Another colour
fundo-other-ok = Use
fundo-other-error = Write the colour as #rrggbb, for example #8a4dff.
fundo-cancel = Cancel
fundo-use = Use now
fundo-note-changed = Saved as a variation. The original stays as it is.
fundo-note-live = This background is already on air.
fundo-note-preview = The preview does not change the projector.
fundo-all-settings = All settings…
fundo-menu-edit = Edit…
fundo-menu-favorite = Add to favourites
fundo-menu-unfavorite = Remove from favourites
fundo-menu-export = Export video…
fundo-menu-delete = Delete
fundo-delete-title = Delete background
fundo-delete-body = Delete { $name }? This cannot be undone.
fundo-delete-used = Delete { $name }? A song uses it, and goes back to the run order's background.
fundo-back = Backgrounds
fundo-add-movement = Add movement
fundo-remove-movement = Remove movement
fundo-tab-colours = Colours
fundo-tab-layers = Layers
fundo-strength = Intensity
fundo-zoom = Zoom
fundo-variation = Pattern
fundo-hue = Shift colours
fundo-saturation = Saturation
fundo-layer-speed = Pace
fundo-search-modelos = Search looks
fundo-keep-colours = Keep my colours
fundo-modelos-empty = No looks found
fundo-movement = Movement
fundo-prev-movement = Previous movement
fundo-next-movement = Next movement
fundo-brightness = Brightness
fundo-speed = Speed
fundo-bpm = BPM
fundo-beats = Beats per loop
fundo-tap = Tap the beat
fundo-vignette = Dark edges
fundo-dither = Smooth gradient
fundo-lyrics = Show sample lyrics
fundo-preview-sample = Great is the Lord
fundo-preview-sample-more = and most worthy of praise
fundo-speed-value = loops in { $time }
fundo-tip-movement = The shape that moves on the screen
fundo-tip-brightness = Makes the background lighter or darker
fundo-tip-speed = Time until the movement starts over: shorter is faster
fundo-tip-bpm = Beats per minute of the song, so the background keeps its beat
fundo-tip-beats = How many beats go by before the movement starts over
fundo-tip-tap = Click in time with the song and the background follows
fundo-tip-vignette = Darkens the edges of the screen
fundo-tip-dither = Hides the stripes where one colour fades into another
fundo-tip-strength = How much this movement shows over the others
fundo-tip-zoom = Makes the pattern larger or smaller
fundo-tip-variation = Rearranges the shapes
fundo-tip-hue = Changes the colours of this movement
fundo-tip-saturation = Makes the colours more vivid or more faded
fundo-tip-layer-speed = Makes this movement go faster than the first one
fundo-name = Name
fundo-save = Save
fundo-save-new = Save as new
fundo-use-screen = Use on screen
fundo-save-later = Save for later
fundo-foot = The screen only changes when you click Use on screen.
fundo-foot-live = The screen keeps the earlier version until you click Use on screen.
fundo-style = Style
fundo-see-all = See all { $count }
fundo-more-settings = More settings…
fundo-back-to-page = Back
fundo-all-styles = All…
fundo-page-settings = Settings…
fundo-variation-hint = Change something to keep the variation.
edit-saved = Saved
fundo-sortear = Surprise me
fundo-start-from = Start from a look
fundo-all-colours = All…
fundo-keep-on-draw = “Surprise me” keeps
fundo-edit-name = Change the name
fundo-change-colour = Change one colour
fundo-custom-colours = Your colours
fundo-title-edit = Edit background
fundo-title-more = More settings
fundo-title-styles = All styles
fundo-tab-settings = Settings
plugins-look-aurora = Aurora
plugins-look-clouds = Clouds
plugins-look-rays = Light rays
plugins-look-mesh = Mesh
plugins-look-silk = Silk
plugins-look-embers = Embers
plugins-look-aurora-stars = Aurora with stars
plugins-look-dawn = Dawn
plugins-favorites = Favourites
plugins-family-navy = Navy
plugins-family-blue = Blue
plugins-family-gold = Gold
plugins-family-green = Green
plugins-family-violet = Violet
plugins-family-neutral = Neutral
plugins-export-running = Exporting… { $percent }%
plugins-export-done = Export finished.
plugins-export-failed = Export failed.
plugins-export-no-ffmpeg = This computer does not have ffmpeg, the program that writes videos.
plugins-export-too-large = This size is larger than the graphics card can draw.
plugins-export-title = Export background
plugins-export-filter = Video
plugins-export-card = Export video
plugins-export-size = Size
plugins-export-fps = Frames per second
plugins-export-format = Format
plugins-export-go = Export…
plugins-export-full-hd = Full HD
plugins-export-4k = 4K
plugins-export-hd = HD
plugins-export-wide = 5760×1200
plugins-export-portrait = 1080×1920
plugins-export-projector = Projector
plugins-recipe = Recipe { $n }
plugins-scene-0 = Aurora
plugins-scene-1 = Clouds
plugins-scene-2 = Bokeh
plugins-scene-3 = Waves
plugins-scene-4 = Light rays
plugins-scene-5 = Starfield
plugins-scene-6 = Horizon
plugins-scene-7 = Embers
plugins-scene-8 = Snow
plugins-scene-9 = Silk
plugins-scene-10 = Lava lamp
plugins-scene-11 = Mesh
plugins-scene-12 = Caustics
plugins-scene-13 = Mandala
plugins-scene-14 = Light leaks
plugins-scene-15 = Nebula
plugins-scene-16 = Contours
plugins-scene-17 = Constellation
plugins-scene-18 = Stained glass
plugins-scene-19 = Ripples
plugins-scene-20 = Sunbeams
plugins-scene-21 = Sun glitter
plugins-scene-22 = Meadow
plugins-scene-23 = Golden hills
plugins-scene-24 = Rain of light
plugins-scene-25 = Silver lining
plugins-scene-26 = Fireflies
plugins-scene-27 = River of light
plugins-scene-28 = Ocean swells
plugins-scene-29 = Rainbow
plugins-scene-30 = Dandelions
plugins-scene-31 = Pool light
plugins-scene-32 = Sunburst
plugins-scene-33 = Sun halo
plugins-scene-34 = Kaleidoscope bloom
plugins-scene-35 = Polygon rings
plugins-scene-36 = Hex glow
plugins-scene-37 = Flowing lines
plugins-scene-38 = Rainbow arcs
plugins-scene-39 = Diamond lattice
plugins-scene-40 = Sunburst rays
plugins-scene-41 = Sliding bands
plugins-scene-42 = Halftone waves
plugins-scene-43 = Paper layers
plugins-scene-44 = Venn circles
plugins-scene-45 = Iso cubes
plugins-scene-46 = Crosshatch flow
plugins-scene-47 = Guilloche
plugins-scene-48 = Prism facets
plugins-scene-49 = Confetti
plugins-scene-50 = Fireworks
plugins-scene-51 = Glitter rise
plugins-scene-52 = Sky lanterns
plugins-scene-53 = Bubbles
plugins-scene-54 = Petals
plugins-scene-55 = Light balloons
plugins-scene-56 = Party ribbons
plugins-scene-57 = String lights
plugins-scene-58 = Comets
plugins-scene-59 = Spark fountains
plugins-scene-60 = Sunburst party
plugins-scene-61 = Firefly swarm
plugins-scene-62 = Marbled ink
plugins-scene-63 = Liquid plasma
plugins-scene-64 = Liquid metal
plugins-scene-65 = Flow strands
plugins-scene-66 = Fluted glass
plugins-scene-67 = Oil slick
plugins-scene-68 = Smoke plumes
plugins-scene-69 = Watercolor
plugins-scene-70 = Grain waves
plugins-scene-71 = Flowing ribbons
plugins-scene-72 = Vortex
plugins-scene-73 = Moire
plugins-scene-74 = Orbs
plugins-scene-75 = Liquid grid
plugins-scene-76 = Halftone flow
plugins-scene-77 = Fading bars
plugins-scene-78 = Slanted bars
plugins-scene-79 = Textured bars
plugins-scene-80 = Glowing bars
plugins-scene-81 = Solid bars
floating-sheet-fundo = Animated background
floating-sheet-text-models = Text look
menubar-phone-on = Phone · on, connected: { $n }
menubar-obs-warning = OBS · not connected
menubar-updates-new = Updates · new version
settings-updates-current = Current version: { $version }
settings-updates-check = Check for updates
settings-updates-checking = Checking…
settings-updates-latest = You are on the latest version.
settings-updates-new = New version { $version }
settings-updates-notes = What is new
settings-updates-install = Download and install
settings-updates-open-page = Open the release page
settings-updates-manual = Updates are manual on this system: download the new version from the page.
settings-updates-confirm-live = Something is on air. Installing closes Patmos and takes the output off the air. Install anyway?
settings-updates-confirm = Install anyway
settings-updates-cancel = Cancel
settings-updates-downloading = Downloading… { $percent }%
settings-updates-downloading-unknown = Downloading…
settings-updates-ready = The new version is downloaded. Something is on air, so Patmos is waiting for you.
settings-updates-install-now = Install now and close Patmos
settings-updates-auto = Check for updates on start
settings-updates-log = Open log file
settings-updates-log-caption = To send to whoever helps with a problem.
settings-updates-error-not-found = Could not find the published versions.
settings-updates-error-network = Could not reach GitHub. Check the internet and try again.
settings-updates-error-malformed = GitHub answered something Patmos did not understand.
settings-updates-error-missing = This version has no installer to download.
settings-updates-error-hash = The downloaded file does not match what was expected and was discarded. Nothing was installed.
settings-updates-error-disk = Could not save the installer.
settings-updates-error-install = Could not start the installer.
settings-phone-off = Off
settings-phone-on = On · phones connected: { $n }
settings-group-screens = Screens and sound
settings-group-links = Connections
settings-group-system = System
settings-row-screens = Screens
settings-row-obs-down = not connected
settings-row-no-projector = no projector
settings-row-updates-failed = failed
settings-row-updates-new = new version
settings-sound-volume = Volume · { $n }%
settings-output-windowed = The output is in a window: drag it to the right screen.
settings-output-hint = Patmos opens on this screen next time.
settings-output-program-only-hint = Nothing is projected: the church sees nothing until you choose a screen.
settings-screen-program-only = Program only
settings-screen-program-only-detail = for testing
settings-church-screen = Church screen
settings-test-pattern = Show a test pattern
settings-lyric-change = Lyrics change
settings-lyric-smooth = Smooth lyric transition
settings-resume-live = Resume the projection on start
settings-resume-live-hint = Off: Patmos opens with the church screen empty.

run-event = Event
run-lock = Lock to run
run-unlock = Unlock to build
run-sections = Sections
run-sections-add = Section
run-one-section = Keep only one section open
run-save-template = Save as run-order template
run-overwrite-template = Overwrite this run order's template
run-close = Close the run order
run-row-up = Move up
run-row-down = Move down
run-row-remove = Remove
run-row-menu = Item
run-section-menu = Section
run-section-menu-auto = Section  ·  autoplay on
run-section-name = Section name
run-empty = Nothing in the run order yet
run-first-song = Add a song
run-add = Add
run-add-song = Song
run-add-media = Media
run-add-slide = Slide
run-section-add = Add to this section
run-add-section = Section
run-choose-background = Background in this run order…
run-use-background = Use the run order's background
run-rename = Rename
run-heading-name = Run order name
run-rename-title = Rename
run-rename-empty = The name cannot be empty.
run-rename-duplicate = An announcement with that name already exists.
show-in-folder = Show in folder
show-in-folder-failed = The folder could not be opened.
run-template-run = Use the run order's
item-model = Text look
item-fit = How to fill the screen
item-rename = Rename…
run-overwrite-title = Overwrite the template?
run-overwrite-body = The template "{ $name }" takes the sections and checklist of this run order.
run-overwrite-yes = Overwrite
run-remove-live-title = Remove the item on air?
run-remove-live-body = This item is on air. Removing it takes it off the screen.
run-remove-live-yes = Remove
run-close-title = Close this run order?
run-close-body = Something is on air. Closing the run order ends what is on air.
run-confirm-no = Cancel
run-row-remove-many = Remove { $count } items
run-removed-many = { $count } items left the run order
run-remove-many-title = Remove { $count } items?
run-remove-many-live = One of them is on air. Removing them takes it off the screen.
run-remove-section-title = Remove the section { $name }?
run-remove-section-body = { $count ->
    [1] It has 1 item. Remove only the section and keep the item, or remove both.
   *[other] It has { $count } items. Remove only the section and keep the items, or remove everything.
}
run-remove-section-live = One of them is on air: removing the items takes it off the screen.
run-remove-section-only = Section only
run-remove-section-items = Remove the items too
run-locked-notice = The run order is locked. Unlock it to change the items.
run-section-pin = Keep in every run order
run-section-unpin = Stop keeping in every one
run-section-fixed = In every run order
run-add-fixed = { $name } (in every one)
run-remove-fixed-body = { $count ->
    [0] It is in every run order.
    [1] It is in every run order, with 1 item. The songs, slides and media stay in the Library.
   *[other] It is in every run order, with { $count } items. The songs, slides and media stay in the Library.
}
run-remove-fixed-live = What is on air leaves the screen.
run-remove-fixed-here = Only from this one
run-remove-fixed-everywhere = From every run order
run-fixed-done = { $name } is in every run order
run-unfixed-done = { $name } is now only in this run order
run-removed-here = { $name } left this run order
run-removed-everywhere = { $name } left every run order
run-fixed-locked = Also changed in the locked run order: { $name }
undo = Undo
undo-on-air = This item is on air
run-removed = { $name } left the run order
reset-done = Everything left the screen
fundo-discarded = Changes discarded
run-drop-busy = Finish what is open in the centre before dropping files.
check-foot = Checklist
check-foot-count = { $done }/{ $total }
check-foot-empty = This run order has no checklist yet. Write the first item below.
check-new-ph = Write an item and press Enter
check-remove = Remove item
an-new-name = New announcement
an-new-row = + New announcement
an-name = Name
an-text = Text
an-text-ph = The announcement text
an-preview = Preview
an-pos-top = Top
an-pos-centre = Middle
an-pos-bottom = Bottom
an-motion-still = Still
an-motion-scroll = Scroll
an-where-top = top
an-where-centre = middle
an-where-bottom = bottom
an-how-still = still
an-how-scroll = scrolling
an-secs-n = { $n } s
an-forever = Until removed
an-on-air-pill = ON AIR
an-hint = F6 takes every announcement off.
an-put-on-air = Put on air
an-take-off = Take off air
an-delete = Delete
an-delete-title = Delete announcement
an-delete-body = Delete "{ $name }" from the library?
an-none = No announcements. Create the first one.
run-announce-publish = Put on air
run-announce-section = Announcements
orders-upcoming = Upcoming
orders-past = Past
orders-none = None.
orders-open-tag = open
orders-new = New run order · start from
orders-no-sections = no sections
orders-copy-of = Copy of { $name }
orders-edit-templates = Edit templates…
orders-day = Day
orders-day-back = Previous day
orders-day-on = Next day
orders-time = Time
orders-time-other = Other
orders-hint = The new run order opens in place of the current one.
orders-today = today
orders-tomorrow = tomorrow
orders-yesterday = yesterday
orders-more = More options
orders-rename = Rename
orders-reschedule = Change day and time
orders-delete = Delete
orders-editing = Edit run order
orders-copy-last = Copy the last one
orders-copy-none = None on this weekday
setup-save-run = Save
setup-cancel = Cancel
orders-deleted = Run order "{$name}" deleted
orders-date = { $weekday ->
    [sun] Sun
    [mon] Mon
    [tue] Tue
    [wed] Wed
    [thu] Thu
    [fri] Fri
    [sat] Sat
   *[other] { $weekday }
} { $month ->
    [m1] Jan
    [m2] Feb
    [m3] Mar
    [m4] Apr
    [m5] May
    [m6] Jun
    [m7] Jul
    [m8] Aug
    [m9] Sep
    [m10] Oct
    [m11] Nov
    [m12] Dec
   *[other] { $month }
} { $day }
setup-mode-blank = Blank
setup-create = Create run order
templates-duplicate = Duplicate
templates-copy-name = { $name } (copy)
setup-new-template = + New template
setup-no-templates = No run-order templates yet.
setup-open = Open
setup-copy = Copy
setup-confirm-create = Create a new run order?
setup-confirm-create-body = Something is on air. Creating the run order ends what is on air.
setup-confirm-open = Open another run order?
setup-confirm-open-body = Something is on air. Opening another run order ends what is on air.
setup-confirm-yes = Continue
setup-confirm-no = Cancel
setup-name = Name
setup-sections = Sections
setup-times = Times
setup-checklist = Checklist
setup-add-section = + Section
setup-add-time = + Time
setup-add-check = + Item
setup-remove = Remove
setup-new-template-name = New template
setup-error-name = Give the template a name.
setup-error-time = A time is not HH:MM.
setup-error-duplicate = A template with this name already exists.

auto-open = Section autoplay…
run-auto-mark = AUTO
auto-title = Section autoplay
auto-count = { $n } items with an image, video or slides
auto-secs = Seconds per item
auto-secs-value = { $seconds } s
auto-end = At the end
auto-once = Stop
auto-loop = Start again
auto-transition = Transition between items
auto-tr-cut = Cut
auto-tr-fade = Fade
auto-start = Start autoplay
auto-stop = Stop autoplay
auto-section-empty = This section has no image, video or slides.

song-live-tag = ON AIR
# The slide that the next step shows: a word and the key.
song-next-tag = Next →
song-end = End of the song
song-end-next = End of song · { $key } next item
why-last-slide-next = This is the last slide. { $key } opens the next item.
song-slides-empty = This song has no slides.
song-slide-edit = Edit text
song-slide-update = Update
song-slide-cancel = Cancel
song-slide-note-heading = Note
song-search-none = None
song-search-slides = Find in the lyrics ({ $key })
find-in-lyrics = Find in the lyrics
song-search-prev = Previous slide with the word
song-search-next = Next slide with the word

song-preview-empty = Choose a slide to see it here

text-models-locked = The default text look cannot be changed or deleted. Create a new one from it.

lib-used = In run order
lib-used-again = In run order · +1
lib-kind-song = Lyrics
lib-kind-slides = Slides
lib-kind-announcement = Announcement
lib-in-run = In the run order
lib-upload = Bring from the computer
lib-upload-filter = Images, videos and lyrics

lib-slides-empty = No decks yet. Create one above.
lib-use-background = Use as the run order background
lib-tab-all = All
lib-hint-all = Click to choose; Ctrl or Shift choose several.
lib-all-empty = The library is empty
lib-tab-songs = Lyrics
lib-tab-slides = Slides
lib-tab-media = Media
lib-tab-announce = Announcements
lib-pane-background = Use as background
lib-create = Create
lib-make-from-this = Make from this
lib-make-image = Image
lib-make-variation = Variation
lib-from-slides = Slides
lib-from-lyrics = Lyrics
lib-export-file = Export…
lib-exported = File exported
lib-linked-to = Linked to
lib-announcement-made = Announcement “{ $name }” made
lib-make-copy = Copy
lib-copy-name = { $name } (copy)
lib-slides-made = Slides “{ $name }” made
lib-make-video = Video
lib-making-video = Making the video…
lib-video-made = Video “{ $name }” made
lib-making-image = Making the image…
lib-make-image-failed = The image could not be made.
lib-image-made = Image “{ $name }” made
lib-look-deleted = Background “{ $name }” deleted
lib-tab-looks = Animated backgrounds
lib-looks-empty = No animated background kept. Use “Create” to make one.
lib-nothing-named = Nothing with “{ $name }”
lib-create-look-named = Make the background “{ $name }”
lib-make-song = Lyrics
lib-make-look = Animated background
lib-make-look-hint = Make a background that moves
lib-make-slides = Slides from images…
lib-make-slides-folder = Slides from a folder…
lib-make-announcement = Announcement
lib-make-files = Bring from the computer…
lib-make-lyrics = Import a lyrics folder…
lib-make-song-hint = Write or paste the words
lib-make-slides-hint = Choose images on the computer
lib-make-slides-folder-hint = Every image in a folder
lib-make-announcement-hint = A written notice on the screen
lib-make-files-hint = Images, videos and lyrics
lib-make-lyrics-hint = Many songs at once
lib-pick-item = Choose an item to see what you can do with it.
lib-chosen-n = { $count } chosen
lib-order-title = Order
lib-only-title = Show only
lib-only-collection = One collection…
lib-only-colour = One colour…
lib-only-all = Clear the filter
lib-order-recent = Recently used
lib-order-name = By name
lib-view-tiles = Show as tiles
lib-view-list = Show as a list
outside-edit = Add it to the run order to change its images or name.
lib-show-now = Put on air
lib-add-in = Add to { $section }
lib-add-n-in = Add { $count } to { $section }
lib-add-end = Add to the end of the run order
lib-add-n-end = Add { $count } to the end of the run order
lib-text-look-row = Text look…
lib-import-row = + Import folder…
lib-filter-images = Images
lib-filter-videos = Videos
lib-import-media = Import…
lib-all-media = All media
lib-new-collection = + New collection
lib-collection-name = Collection name
lib-collection-in = Put in { $name }
lib-collection-out = Take out of { $name }
lib-collection-taken = There is already a collection with that name.
lib-collection-deleted = Collection { $name } deleted. Its media stay in the library.
lib-hint-songs = Click a song to see it; Enter adds it.
lib-hint-media = Click to choose; Ctrl or Shift choose several.
lib-hint-slides = Click a deck to choose it.
lib-hint-chosen =
    { $count ->
        [one] 1 chosen
       *[other] { $count } chosen
    }
preview-slides =
    { $count ->
        [one] 1 slide
       *[other] { $count } slides
    }
preview-arrangement = Arrangement
preview-more = More actions
preview-new-version = New version
preview-rename-version = Rename version
preview-delete-version = Delete version

version-edit = Edit
version-rename-hint = Version name
version-delete-title = Delete version
version-delete-body = Delete the version "{ $name }" of "{ $title }"?
version-delete-uses =
    { $count ->
        [0] No run-order item uses this version.
        [1] 1 run-order item uses this version and will move to the first version.
       *[other] { $count } run-order items use this version and will move to the first version.
    }

page-back = Back
edit-song = Edit song
song-editor-version-taken = This song already has a version with that name.

## The song page (part 05)
song-page-add-version = New version (a copy of this one)
song-page-more = More
song-page-rename-version = Rename version
song-page-delete-version = Delete version
song-page-lyrics-hint = Paste or type the lyrics. A blank line splits stanzas; [Name] names a section.
song-page-split-stanza = Stanza
song-page-split-one = 1 line
song-page-scope-here = This run order
song-page-scope-song = In the song
song-page-restore = Use the song's
song-page-arrangement = ARRANGEMENT  ·  DRAG TO CHANGE
song-page-slides = SLIDES  ·  { $n }
song-page-add-section = + Add section
song-page-done = Done
song-page-saved = Changes saved  ·  Ctrl+Z undoes
song-page-unsaved = Not saved: { $why }
song-page-copy-name = Copy { $n }
song-page-rename-title = Rename version

# New song (part 05, ticket 04)
new-song-title = New song
new-song-verse = Verse
new-song-adding = Adding to { $section }
new-song-end = End of the run order
new-song-adding-end = Adding to the end of the run order
new-song-paste = 1   PASTE THE LYRICS
new-song-paste-hint = Paste the lyrics here. The first line is the title; an empty line separates the stanzas.
new-song-paste-hint-author = Paste the lyrics here. The first line is the title and the second is the author; an empty line separates the stanzas.
new-song-paste-hint-lyrics = Paste the lyrics here, from the first line; an empty line separates the stanzas.
new-song-check = 2   CHECK
new-song-title-line = Title on line 1
new-song-author-line = Author on line 2
new-song-title-field = Title
new-song-artist-field = Author
new-song-artist-hint = Optional
new-song-split = LINES PER SLIDE
new-song-look = { $count ->
    [0] HOW IT LOOKS
    [1] HOW IT LOOKS  ·  1 SLIDE
   *[other] HOW IT LOOKS  ·  { $count } SLIDES
}
new-song-esc = Esc discards.
new-song-save-only = Save only
new-song-save-add = Save and add
new-song-save-add-in = Save and add to { $section }
new-song-exists = Already there: { $song }
new-song-use = Use it
new-song-as-version = Save as a version
new-song-version-name = Version { $number }
new-song-discard-title = Discard the song?
new-song-discard-body = The pasted lyrics were not saved.

## Text look (page)
text-look-title = Text look
text-look-new = New
text-look-used-by =
    { $count ->
        [one] used by 1 song
       *[other] used by { $count } songs
    }
text-look-sample-short = Short verse
text-look-sample-long = Long verse
text-look-group-outline = Outline
text-look-shadow-on = shadow
text-look-off = none
text-look-colour-white = white
text-look-colour-black = black
text-look-colour-grey = grey
text-look-colour-yellow = yellow
text-look-colour-orange = orange
text-look-colour-red = red
text-look-colour-pink = pink
text-look-colour-purple = purple
text-look-colour-blue = blue
text-look-colour-green = green

# Record timings (09-recording)
record-key-space = Space
record-now = Now · line { $n } of { $total }
record-lines = { $count ->
    [one] { $count } line
   *[other] { $count } lines
}
record-marking = marking…
record-hint = Play the song; Space when each line starts.

start-title = Three steps to start
start-skip = Skip
start-screen = The church's screen
start-screen-found = Found: { $name }.
start-screen-how = Show the test picture and see if it is on the wall.
start-screen-look = Look at the wall. Is the test picture there?
start-screen-none = Connect the projector or the TV to this computer. It shows up here by itself.
start-screen-later = If it is not with you now, do the other steps first.
start-screen-test = Show the test
start-screen-seen = Yes, it is there
start-screen-other = Another screen…
start-screen-unnamed = Projector
start-songs = Songs
start-songs-1 = Paste the lyrics of a song,
start-songs-2 = or import a folder with the lyrics files you already have.
start-songs-paste = Paste lyrics
start-songs-folder = Import a folder…
start-run = First run order
start-run-1 = Put the songs in the order of the service.
start-run-2 = Then click each slide to show it.
start-run-make = Make the run order
start-emet = Does the church use Emet? Connect it for the songs and the run order.
lib-create-song = Write the lyrics “{ $name }”
bg-import-title = Import backgrounds

ready-title = Before the service
ready-again = Check again
ready-checking = Checking…
ready-good = All ready
ready-problems = { $count ->
    [1] 1 item with a problem
   *[other] { $count } items with a problem
}
ready-all-fine = The files, the songs, the screen and the sound are ready.
ready-screen = The church's screen
ready-sound = Sound
ready-background = The run order's background
ready-video-missing = The video { $file } is not in its folder.
ready-image-missing = The picture { $file } is not in its folder.
ready-video-damaged = The video { $file } does not open.
ready-image-damaged = The picture { $file } does not open.
ready-pictures = { $bad } of the { $total } pictures do not open.
ready-no-slides = The song has no slide.
ready-no-projector = The projector is not connected to this computer.
ready-sound-gone = The chosen sound output is not connected.
ready-muted = The sound is muted, and there is a video in the run order.
ready-fix-file = Choose the file…
ready-fix-item = Open the item
ready-fix-screens = Open Screens
ready-fix-sound = Open Sound
ready-choose-title = Choose the file
ready-wrong-kind = Choose a file of the same kind: a picture for a picture, a video for a video.
sound-test-heading = Test
sound-test = Test the sound
sound-test-hint = Plays a short sound on the chosen output, at the service's volume.
sound-test-muted = Turn mute off to test.
sound-test-failed = The sound did not play. Choose another sound output.

# The search of everything (Ctrl/Cmd+K)
find-words-lyrics = songs music hymns
find-any-hint = Search songs, backgrounds, slides, run orders or settings
find-any-recent = Opened last
find-any-found = Found
find-any-none = Nothing to show
find-any-open = Open
find-any-use = Use now
find-any-show = Show in library
find-any-fundo = Background
find-any-setting = Setting
find-any-volume = Volume
fundo-used = Background in use: { $name }
# Other words people type for a setting, in any order.
find-words-screen = projector projection tv hdmi monitor second display
find-words-test-screen = projector pattern test image
find-words-smooth = fade transition animation
find-words-lyric-time = fade transition delay time speed milliseconds
find-words-resume = continue restore startup open projector
find-words-sound-output = audio speaker speakers mixer headphones microphone device card hdmi
find-words-volume = sound audio loud quiet level
find-words-mute = sound audio silence silent
find-words-test-sound = sound audio check hear
find-words-remote = phone mobile remote control wifi qr
find-words-address = ip network link url server
find-words-paired = phones devices revoke remove
find-words-obs = obs broadcast stream youtube scene recording
find-words-obs-links = obs broadcast browser captions lyrics stream
find-words-password = password key token access login
find-words-language = language english portuguese idioma
find-words-updates = version new upgrade news
find-words-log = error problem support help log
find-any-add = Add to the run order
find-any-close = Close
find-any-song = Song
find-any-announcement = Announcement
find-any-section = Section
find-any-run = Run order
find-any-page = Page
find-any-create = Create
find-any-image = Image
find-any-video = Video
find-any-images = { $count ->
    [1] 1 image
   *[other] { $count } images
}
find-any-run-unnamed = Run order without a name
find-any-new-run = New run order
find-any-new-announcement = New announcement
find-any-new-song = New song "{ $name }"
find-any-new-song-note = Opens the page, with the title


# Tips and why a control is dimmed (15-ux/44)
tip-reset = Clear all: takes everything off the screen. Undo brings it back.
tip-hide-text = Hide text: the church sees the background without the words.
tip-black = Black: the church screen goes all black.
tip-clear-background = Hide background: the words stay on black.
tip-freeze = Freeze: the church keeps seeing this slide while you work.
tip-stop-announcements = Stop announcements: they leave the screen.
tip-auto = Auto: the slides move on their own.
tip-previous = Previous: one slide back.
tip-next = Next: one slide on.
why-nothing-on-air = Nothing on air
why-video = Not for a video
why-images = Not for images
why-recording = Recording the timings
why-no-announcement = No announcement on air
why-first-slide = This is the first slide
why-last-slide = This is the last slide
why-busy = Finish what is open in the centre
why-nothing-open = Nothing open
why-choose-song = Choose a song
why-choose-media = Choose a file
why-choose-deck = Choose a deck
why-choose-announcement = Choose an announcement
why-choose-item = Choose an item
lib-look = Animated background
why-look = An animated background does not go in the run order
run-locked = The run order is locked
bar-mark-black = Black · F3
bar-mark-frozen = Frozen · F5
song-waiting-tag = Waiting
notice-black-waiting = The screen is black · F3
record-discarded = Recording discarded
view-shortcuts = Shortcuts
shortcuts-title = Keyboard shortcuts
shortcuts-slides = Slides
shortcuts-screen = Screen
shortcuts-find = Find
shortcuts-build = Build
key-space = Space
sc-next = Next slide
sc-previous = Previous slide
sc-step = Change slide, even while typing
sc-section = Go to part 1 to 9
sc-enter = Put the marked one on air
sc-play = Play or pause the video
sc-restart = Restart the video
sc-seek = Back or forward 5 s
sc-item = Open the previous or next item
sc-black = Black
sc-text = Hide the text
sc-background = Remove the background
sc-freeze = Freeze
sc-announce = Remove the announcements
sc-projection = Turn the projection on or off
sc-reset = Clear all
sc-find = Find a song or in the open lyrics
sc-find-slides = Find in the slides
sc-shortcuts = This page
sc-escape = Close or go back
sc-undo = Undo
sc-select-all = Select all
sc-remove = Remove from the run order
sc-move = Move in the run order
shortcuts-clicker = Slide clicker: forward and back change the slide.
video-left = { $time } left
# What a failure says: what happened and what to do.
error-generic = That did not work. Nothing was lost. Try again; if it happens again, see Settings ▸ Updates ▸ Open log file.
error-disk-full = The disk is full. Free some space and try again.
error-permission = Patmos is not allowed to use that file or folder. Choose another place.
error-file-gone = The file is no longer there. If it was on a USB stick, plug it in again.
error-file = A file could not be read or written. Try again; if it happens again, see Settings ▸ Updates ▸ Open log file.
error-song-file = That song file could not be read. Open it and check the title and the sections.
error-not-found = That was already deleted from the library. Close the screen and open it again.
error-already-open = Patmos is already open in another window. Close it and try again.
error-bad-date = That date does not exist. Choose another one.
error-unsupported-media = Patmos does not open this kind of file. Export it as JPG or PNG.
error-built-in = This one comes with Patmos and cannot be deleted.
error-duplicate = There is already one called { $name }. Choose another name.
error-template = This text look has a value Patmos does not accept. Check the fields.
error-timing = The recorded timing of this song could not be read. Record it again.
error-migration = The library could not be updated for this version. It is as it was. Send the log file to whoever looks after this computer.
error-not-song = This only works on a song.
error-wrong-media = The other kind of file goes here: check whether it needs a picture or a video.
error-empty-deck = A deck needs at least one picture.
error-empty-name = Give it a name.
error-last-version = A song needs at least one version.
error-empty-label = Write the text of the item.
error-bad-time = Write the time like this: 19:30.
error-encaixe = Choose Fill, Fit, Stretch or Original.

## Cópia de segurança
floating-backup = Backup
backup-what = One file with the songs, the run orders and the media. Keep it on another computer or a USB stick.
backup-without = Access keys and paired phones are left out.
backup-save = Save a copy…
backup-restore = Restore…
backup-restore-hint = Restore swaps the library for the copy's when Patmos next opens. The one here now is kept beside it.
backup-last = Last copy: { $when }
backup-never = No copy was made yet.
backup-saved = Copy saved to { $file }
backup-ready = The copy is ready. Close Patmos and open it again to use it.
backup-live = Nothing can be restored while something is on air. End it first.
backup-damaged = This file is not a whole Patmos copy. Nothing changed.
backup-newer = This copy was made by a newer Patmos. Update Patmos and try again.
backup-saving = Saving the copy…
backup-reading = Reading the copy…
backup-restored = Copy restored. The library from before is in { $folder }
backup-save-title = Save a backup
backup-restore-title = Restore a backup
backup-filter = Patmos copy
startup-restore-failed = The copy could not be restored. The library from before is in the before-restore folder, beside Patmos's data.

## Comparar
compare-open = Compare with Emet's
compare-patmos = IN PATMOS
compare-emet = FROM EMET
compare-changed = { $count ->
        [1] 1 line differs
       *[other] { $count } lines differ
    }
compare-same = The two lyrics are the same.
compare-use-patmos = Use the Patmos one
compare-use-emet = Use the Emet one
compare-used-emet = Emet's lyrics are in use. The ones before stay as the version "Patmos".
programa-place = Where to show Program
programa-in-panel = In this panel
programa-floating = Floating window
programa-under = Under the run order
programa-close = Close the window
programa-resize = Drag to resize
programa-drop = Drop Program here

# Names a screen reader gives to what is only drawn
window-maximize = Maximize window
window-restore = Restore window
window-close = Close window
deck-card-name = Image { $n }
edit-file-back = Library
edit-file-name = Name
edit-file-fit = Fit on screen
edit-file-collections = Collections
edit-file-preview = Preview. The projector does not change while you edit.
edit-file-new-collection = + New
edit-file-new-collection-title = New collection
edit-file-on-air = On air: what you change shows on the projector.
edit-deck-from-library = From library
edit-deck-add-pictures = + Picture
edit-deck-picture = Picture
edit-deck-earlier = Earlier
edit-deck-later = Later
edit-deck-remove = Remove
