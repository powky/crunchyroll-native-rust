# Changelog

## 1.1.0 — 2026-12-27

Most of this release comes from [zoeysmith37's fork](https://github.com/zoeysmith37/crunchyroll-native-rust)
(1.0.5 to 1.4.0), reviewed, adjusted and tuned here. Thank you!

### Added

- **The Magic Remote's pointer works.** Point at anything to focus it, click to choose it, and turn the wheel to
  scroll. In the player, moving the pointer brings the controls up and a click on the bar goes there. The arrows hide
  the pointer and everything is as before.
- **Subtitles drawn by the app**, now the default. The language changes at once, with no black screen, and their size,
  font (Inter, Fira Sans, Nunito or Noto Serif), colour and timing can be set in Settings or from a new button in the
  player, with a live preview. They're plain text: signs show at the top instead of in their place. For Crunchyroll's
  own styling, choose Settings → Playback → Subtitles → "Burned into the video"; that's also what plays in languages the
  fonts haven't got.
- **Subtitles that Crunchyroll has out of sync are put right.** Some episodes have a language whole seconds off (Dragon
  Ball Super 77 and 78 in Spanish are 15 s early, burned in too). The app compares it with the episode's other
  languages and moves it when they agree, and says so on screen. When it isn't certain it leaves them as they are.
- **Automatic quality that follows the network.** It starts at 1080p and only drops when the network can't keep up:
  with plenty of video ready, one slow moment is waited out. It goes back up once the network has recovered. A fixed
  quality stays fixed.
- **A video that stops while playing picks up where it was by itself** ("Reconnecting…"), up to three times.
- **Settings → Account → Open my last profile**, to skip the profile picker at launch. Off unless turned on.
- **Settings → Playback → Button names**, for the names under the player's buttons. Off unless turned on.
- **Newer TVs (webOS 23 and later), experimental.** They have LG's Widevine library under another name; the player uses
  whichever of the two the TV has. For a TV it doesn't play on yet, `drm.json` can change how the TV is told about the
  protected video, without rebuilding (see the README). It can only choose between the TV's own two libraries, and
  can't lower the protection.

### Changed

- **Video stays encrypted all the way to the TV's secure decoder.** It used to go through the app's memory already
  decrypted on its way to the TV's player; now LG's library wraps it for the TV's secure video path, as on newer TVs.
- The player's buttons no longer show their names, unless Settings say so, and quality is an HD box instead of a gear.
- Holding an arrow on the seek bar speeds up much faster: a whole episode takes about 3.5 s.
- Changing burned-in subtitles or the quality is faster: it plays from the stream already open, without taking a
  second one from the account.
- Faster to Home, and less work for the TV's processor while a video plays.
- "4K (2160p)" is gone from Video quality: Crunchyroll's streams stop at 1080p, so it never did anything.

### Fixed

- **The saved sign-in follows the one in use**, so a long evening doesn't end in the activation screen next time, and
  a network or clock problem at launch no longer signs you out.
- **Crunchyroll's own Home rows and new profiles are in the interface's language.** They were always in Spanish.
- **A failed request no longer leaves the app stuck**: the profile editor, the sign-in code, the start screen, rows
  and season lists all recover.
- Rows of another profile no longer end up in Home, and Back while a profile loads goes back to the profiles instead
  of closing the app.
- Leaving the player cancels what it was still opening, so no stream is held for nobody.
- The seek bar's knob no longer jumps back for a moment after a seek.
- "Mark season as watched" marks the season you came from, not the last one crossed on the way.
- When a height comes at two bitrates, the better one plays.
- `serde_json`, `url` and `cookie` updated past their security advisories.

## 1.0.4 — 2026-11-16

### Fixed

- **The TV's decoders are given back when an episode ends.** The player stopped but stayed registered with the TV,
  holding a video and an audio decoder, so after one or two episodes the next one couldn't start until the app was
  restarted, and LG's screensaver came up over a playing episode. Now nothing is left once the player closes.
- **Seeking with held arrows no longer runs away.** A press jumps 5 seconds; held, an arrow jumps at most 4 times a
  second and further the longer it's held (10, 20, then 30 s; 60 and 90 on the bar with its thumbnails). Letting go
  starts over at 5 s.

### Changed

- The player's controls always come up on play/pause.
- OK with the controls hidden is play/pause.

## 1.0.3 — 2026-11-15

### Fixed

- **The next episode no longer gets stuck.** When the screensaver covered a paused video, webOS minimized the app
  and the TV refused it the video decoder ("Resource Allocation Error (601)"), so the next episode never started
  until the app was restarted. A start that fails is now tried again (twice, once the app is back in front), OK
  tries again after that, and a new video waits for the last one to give the decoder back.
- **OK on the seek bar no longer pauses.** It only confirms a move of the knob; play/pause is the button below it.
  Pausing there left the controls on screen for good.
- A pause the TV ignores is asked again, and the controls follow what the picture does.

### Changed

- **No spoilers while an episode loads:** a black screen with the series and episode number, no still and no
  episode name until the video plays.
- Up from the seek bar puts the controls away (it still goes to Skip intro / Next episode when they show).

### Added

- **Settings → Advanced → Detailed log:** timestamped lines for every request and how it ended, playback states,
  pauses, seeks and decoder hand-overs. `crunchy.log` keeps the two runs before it.

## 1.0.2 — 2026-11-11

- The interface follows the TV's language (English, Spanish, Portuguese, French, German, Italian), with a setting to
  pick another one.
- Skip intro / recap / credits comes up on its own as that part starts, for 5–30 seconds (a setting), then shows
  with the controls.
- Smaller player controls as an option; the times line up with the title.
- Framework7 Icons (MIT) replace Material Icons. The project is MIT-licensed and the IPK carries the license.

## 1.0.1 — 2026-11-11

- The episode behind the focused play button is looked up ahead: OK to first frame in 2.0 s.
- Less work at rest: 1.2 % of one CPU core while nothing moves.

## 1.0.0 — 2026-11-11

- First release: home, series and movie pages, Simulcast, Series, Movies, Music, My List and Search; the player
  with seek thumbnails, skip buttons, next episode and audio, subtitle and quality menus; device-code sign-in and
  profiles.
