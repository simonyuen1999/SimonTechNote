# three.js demo — rotating cube

A minimal, self-contained three.js scene: a teal cube slowly spinning on a dark
background. It is plain HTML and JavaScript with **no build step, no npm install,
and no internet connection required**.

## What you see

A single `<canvas>` filling the browser window, containing one lit cube that
rotates around its vertical axis. The scene is drawn with WebGL 2.

## Run it

Because the page uses ES modules, browsers block it on `file://` URLs. Serve the
folder over HTTP instead:

```bash
# from this directory
python3 -m http.server 8099
```

Then open <http://localhost:8099> (or <http://127.0.0.1:8099>).

Any static server works — for example `npx serve .` or VS
Code's Live Server extension — as long as the URL points at the folder that
contains `index.html`.

Stop the server with `Ctrl+C`.

## Project structure

```
three-demo/
├── index.html              # the whole demo: markup, styles, and scene code
├── README.md
└── vendor/
    ├── three.module.js     # three.js 0.188.0 (ES module entry point)
    └── three.core.js       # core classes imported by three.module.js
```

`vendor/` holds a pinned copy of three.js so the demo works offline and is not
affected by a CDN being blocked or unreachable. three.js 0.188 ships its build
split into two files; **both are required**, and `three.module.js` imports
`three.core.js` by relative path.

## How it works

The whole scene lives in the `<script type="module">` block of `index.html`:

1. **Load three.js** — a dynamic `import('./vendor/three.module.js')` lets the
   page catch and display a load failure instead of silently showing a blank
   screen. Any error is printed into the red `#error` overlay.
2. **Renderer** — `new THREE.WebGLRenderer({ antialias: true })` creates the
   WebGL canvas; it is sized to the window and appended to `<body>`.
3. **Scene and camera** — a `Scene` with background `#14181c`, and a
   `PerspectiveCamera` (75° field of view) placed at `z = 3`, looking at the
   origin.
4. **Mesh** — a `BoxGeometry` (1×1×1) with a `MeshStandardMaterial` of colour
   `#44aa88`. The material is physically based, so it needs light to be visible.
5. **Lights** — a white `DirectionalLight` (intensity 2.5) positioned at
   `(3, 4, 5)`, plus a soft white `AmbientLight` (intensity 0.5). The ambient
   light guarantees no face is ever pitch black.
6. **Animation** — `renderer.setAnimationLoop` runs once per display frame,
   rotating the cube by 0.01 radians and re-rendering the scene.
7. **Resize** — a `resize` listener updates the camera aspect ratio, projection
   matrix, and renderer size so the canvas follows the window.

### Why the lights are placed like that

A `DirectionalLight` defaults to position `(0, 1, 0)`, which shines straight
down. With a `MeshStandardMaterial`, the cube's camera-facing side receives no
light and renders pure black — and because the default background is also
black, the result looks like the page is empty. Moving the key light to
`(3, 4, 5)` and adding an ambient fill makes the cube clearly visible. This is
the one deliberate change from the classic
[three.js "create a scene" example](https://threejs.org/docs/#manual/en/introduction/Creating-a-scene).

## Requirements

- A modern browser with WebGL 2 and ES module support (Chrome, Edge, Firefox,
  Safari, or a current mobile browser).
- Python 3, Node.js, or any other static file server to serve the folder.

## Troubleshooting

| Symptom | Likely cause |
| --- | --- |
| `Address already in use` when starting the server | Another server already uses port 8099; open that URL, or stop the old process, or pick another port (`python3 -m http.server 8100`). |
| Page is blank and the terminal logs only `GET /` | The HTML was cached from an earlier version — hard refresh with `Cmd+Shift+R` (macOS) or `Ctrl+Shift+R`. |
| Red error box on a dark-red background | The page prints the real error there, e.g. WebGL unavailable or a missing `vendor/` file. |
| `GET /vendor/three.module.js 404` | The server was started from the wrong folder; start it from this `three-demo/` directory. |
| Cube does not spin | The tab is backgrounded (browsers pause animation loops); bring it to the front. |

## Extending the demo

Some natural next steps:

- **Drag-to-orbit** — add `OrbitControls` and an `AnimationMixer` from the
  three.js addons (download `OrbitControls.js` into `vendor/` and adjust its
  import of `three` to the local module path).
- **Shadows** — enable `renderer.shadowMap`, set `castShadow` on the cube and
  `receiveShadow` on a ground plane, and enable `castShadow` on the light.
- **Other geometry/materials** — try `TorusKnotGeometry`, `IcosahedronGeometry`,
  or `MeshPhysicalMaterial` for a glass-like look.
- **Load a model** — add a `.glb` file and load it with `GLTFLoader`.

## License

The demo code is free to use and modify. three.js is MIT-licensed; its license
header is preserved at the top of `vendor/three.module.js`.
