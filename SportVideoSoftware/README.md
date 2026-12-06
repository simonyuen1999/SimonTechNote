# Ball-Path / Shot-Tracer Overlays on Sports Video

How the ball-trajectory graphics in a pickleball coaching video are made, which
software can produce them, and whether the same technique applies to golf,
soccer, tennis and other sports.

Last reviewed: **2026-12-06**.

## Source video

- <https://youtu.be/DykxzZwdj9Q>
- Channel: 匹克视界 (Jayson Pickleball)
- Title: 匹克球混双5.0复盘｜5.0和4.0差在哪？LOB球不慌
  ("Pickleball mixed doubles 5.0 review — what separates 5.0 from 4.0? Don't
  panic on lobs")

## TL;DR

- The trail is **post-production annotation**, not a special camera or a
  real-time tracker. The creator draws/keyframes a short translucent yellow
  stroke over the ball and adds a ring at the bounce point.
- For a phone-only workflow, AI sports apps (PickleVision, SwingVision,
  Shot Tracer, Visaball) do it automatically in minutes.
- For the polished look in the video, use **After Effects + Mocha AE** (or
  DaVinci Resolve Fusion) and hand-key the ball position.
- The same detect → track → smooth → project → draw pipeline works for any
  sport. Golf is easiest, tennis/pickleball is easy, soccer is the hardest.

## What is actually on screen

Frame-by-frame review of the clip shows five separate elements:

| Element | Example | How it is made |
|---|---|---|
| Short translucent yellow stroke following the ball | ~0:54 (lob), ~2:23 (put-away) | Keyframed pen path or tracker-driven stroke |
| Yellow ring / ellipse at the bounce point | ~0:54, ~2:23 | Ellipse shape, stroke only, scale pop on the bounce frame |
| "落点" (landing point) mini-court, bottom right, with red dots | from ~0:33 onward | Top-down court graphic + homography, or placed by hand |
| Slow-motion replay ("回放·慢放 0.5x") | throughout | Speed ramp in the editor |
| Tactical captions and end-of-video stat card | ~4:00 | Text/graphics layers |

The strokes are short, slightly uneven and semi-transparent, which suggests
the creator annotated only a handful of key rallies by hand rather than running
an AI tracker over the full match. That is also why the result looks clean.

## Software options

### Ready-made apps (fastest)

| Use case | Tool | Notes |
|---|---|---|
| Pickleball, phone only, real trail | [PickleVision AI](https://apps.apple.com/cn/app/id6786178393) (iPhone) | "Ball + Trail" mode, speed, player IDs, comet-dust trail |
| Match stats, line calls, highlights | [SwingVision](https://swingvision.com/) | Tennis and pickleball; official tracking app of Tennis Australia, LTA and ITA |
| Golf shot tracer | [Shot Tracer](https://www.shottracerapp.com/) | iOS, Android, PC, macOS; ball flight, swing and putt tracing, 3D map overlays |
| Golf, broadcast-style tracer | [Toptracer](https://www.toptracer.com/) | Range/TV system; the consumer app approximates the TV look |
| Multi-sport phone overlay | [Visaball](https://www.appbrain.com/app/visaball/com.visaball.android.full) | Baseball, softball, tennis, pickleball, soccer; live ball path and strike zone |

Most of these work best on footage recorded inside the app, or on a fixed
camera behind the baseline / behind the ball. They are not general-purpose
editors.

### Desktop editors (full control)

| Tool | Strengths | Cost |
|---|---|---|
| **Adobe After Effects + Mocha AE** | Best tracking, tapered strokes, glow, motion blur, particle trails | Subscription |
| **DaVinci Resolve (Fusion page)** | Planar tracker, paint/stroke nodes, free version is capable; some advanced trackers are Studio-only | Free / Studio |
| **Blender** | Motion tracking + Grease Pencil; steep learning curve | Free |
| **Premiere Pro / Final Cut Pro** | Basic keyframing; weak point tracking | Subscription / one-off |
| **CapCut** | Motion tracking attaches a sticker to a subject; keyframe the rest by hand | Free |

### Coach / analyst telestration tools

The industry term is **sports telestration** — drawing arrows, trails and
circles on game film.

- [Kinovea](https://www.kinovea.org/) — free, open source, Windows; auto-tracks
  a point by pattern matching and draws the trajectory. Best free option for
  manual analysis.
- Dartfish, Hudl SportsCode, OnForm, V1 Sports — commercial coaching suites
  with drawing tools and slow-motion review.

### Custom / automated

Python with OpenCV plus a detector and tracker:

- Detect: YOLO-family models, or TrackNet for small fast balls
  (tennis, badminton, table tennis).
- Track: ByteTrack / BoT-SORT, or a Kalman filter to smooth gaps.
- Project: `cv2.getPerspectiveTransform` / `findHomography` to map pixels to
  court coordinates for the top-down map.
- Render: `cv2.polylines` with a fading alpha tail, or export the track and
  finish in After Effects.

SAM 2-style video segmentation helps when the ball is large enough to segment,
but for a 5-pixel ball the detector is the hard part, not the mask.

## DIY recipe (After Effects)

1. **New comp** matching the footage (e.g. 1920×1080, 60 fps if shot at 60).
2. **Track the ball.** Point tracking often fails on a small, motion-blurred
   ball. The practical method is to keyframe the ball position every 2–3
   frames. If the camera moves, planar-track the court with **Mocha AE**
   first and track the ball relative to that plane.
3. **Convert the track to a path.** Copy the position keyframes, then paste
   them onto a shape layer's **Path** property. After Effects turns the motion
   track into a curve. Run *Window → Smooth* on the keyframes first to remove
   jitter.
4. **Style the stroke.** 4–6 px width, warm yellow, 60–80% opacity, **Taper**
   on both ends, a soft **Glow**, blend mode *Add* or *Screen*.
5. **Animate it.** Keyframe **Trim Paths → End** from 0 to 100 over the flight
   so the line appears to be drawn by the ball, with the tail fading out.
6. **Bounce marker.** Small ellipse, stroke only, scale pop on the bounce
   frame; optionally a dot at the centre.
7. **Mini court.** Draw the court in Illustrator or Figma, then place it with
   **Corner Pin** (or a homography in Fusion/OpenCV) and put the bounce dots at
   the correct court coordinates.

### Comet-trail variant

Instead of a line, rotoscope the ball, duplicate the layer, and apply **Echo**
(time-displaced copies), tinted yellow and set to *Screen*. That is the
"dust trail" look used by apps such as PickleVision.

### Cheaper 80% version

In CapCut or Resolve, keyframe a circle or sticker to follow the ball and draw
a tapered line with the pen tool. This is likely close to what the source video
actually did, and takes minutes per rally rather than hours.

## Applying it to other sports

The pipeline is sport-agnostic: **detect the ball → track → smooth → project →
render a tapered trail**. What changes is how hard detection is.

| Sport | Difficulty | Notes |
|---|---|---|
| Golf | Easiest | Static camera, ball against sky; dedicated apps exist. TV tracers (Toptracer, Hawk-Eye) use calibrated cameras to render a true 3D arc; phone apps approximate it |
| Tennis / pickleball | Easy | High-contrast ball, fixed camera; SwingVision and Hawk-Eye territory |
| Baseball / softball | Easy–medium | Pitch trails and strike-zone overlays are a solved problem (Statcast, Visaball) |
| Badminton / table tennis | Medium | Small but predictable; TrackNet-style models work well |
| Basketball | Medium | Shot arcs are usually drawn from shot-chart data rather than pixel tracking |
| Soccer | Hardest | Ball is small, fast, frequently occluded by legs, and the camera pans. Consumer apps rarely trace it reliably; elite broadcast uses Hawk-Eye / SkillCorner multi-camera systems, and most coaching "paths" are pass maps or arrows from event data, not real ball tracking. Manual telestration still works |

## Shooting tips for trackable footage

- **Tripod / locked-off camera.** Handheld footage needs stabilization and
  plane tracking before any overlay will stick.
- **High shutter speed**, 1/500 s or faster, and **60–120 fps**, to limit
  motion blur and keep the ball visible between frames.
- **Contrast.** A yellow pickleball on a blue court is close to ideal; a white
  soccer ball on grass in shadow is close to worst case.
- **Camera position.** Behind the baseline for pickleball/tennis, behind the
  ball for golf, high and wide for soccer — the whole flight needs to stay in
  frame.
- **Annotate selectively.** A few well-chosen rallies look far better than a
  trail on every shot.

## 2D vs 3D

Any line drawn on the footage is a screen-space projection. It only *looks* 3D
because it follows the ball. A height-accurate arc requires a calibrated camera
plus a known ground plane (homography), multiple cameras, or a launch monitor
(TrackMan for golf, Hawk-Eye for tennis/cricket). For coaching content, a
well-keyed 2D curve plus a ground shadow is usually enough.

## References

- Source video: <https://youtu.be/DykxzZwdj9Q>
- Shot Tracer: <https://www.shottracerapp.com/>
- SwingVision: <https://swingvision.com/>
- PickleVision AI (App Store): <https://apps.apple.com/cn/app/id6786178393>
- Visaball: <https://www.appbrain.com/app/visaball/com.visaball.android.full>
- Kinovea: <https://www.kinovea.org/>
- After Effects motion tracking:
  <https://helpx.adobe.com/after-effects/using/tracking-stabilizing-motion-c.html>
- Toptracer: <https://www.toptracer.com/>
- Hawk-Eye: <https://www.hawkeyeinnovations.com/>
