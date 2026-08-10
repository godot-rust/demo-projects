![logo.png](https://github.com/godot-rust/assets/blob/master/gdext/banner.png?raw=true)

# Demo projects for godot-rust

_**[Website]** | **[Main repo]** |  [Book] | [API Docs] | [Sponsor]_

This repository collects official demos and examples for the **[godot-rust][Main repo]** library. There are few demos at the moment, and we don't
intend to showcase every aspect of the library here. Instead, demos are designed to be more "real-world" oriented, without getting so big
that readers are overwhelmed.

Demo projects do not replace the book and API docs, but are meant to be read in addition. If you're encountering concepts in the
code that seem strange, please check both book and docs first!


## Rust demos

We currently feature the following demo projects:

- [**Hot reload**](hot-reload)  
  Showcases how classes and their state can be hot-reloaded in the Godot editor.

- [**Dodge the Creeps**](dodge-the-creeps)  
  A simple 2D game where you dodge enemies. Good to get an overview of basic godot-rust concepts.
  - Godot upstream demo: [2d/dodge_the_creeps](https://github.com/godotengine/godot-demo-projects/tree/master/2d/dodge_the_creeps)

- [**Squash the Creeps**](squash-the-creeps)  
  A simple 3D game ported from official Godot demo.
  - Godot upstream demo: [3d/squash_the_creeps](https://github.com/godotengine/godot-demo-projects/tree/master/3d/squash_the_creeps)

- [**Net Pong**](net-pong)  
  A networked Pong game, using Godot's high-level multiplayer API with godot-rust.
  - Godot upstream demo: [networking/multiplayer_pong](https://github.com/godotengine/godot-demo-projects/tree/master/networking/multiplayer_pong)


## Running a demo

Build the Rust library, then open the demo's `godot/project.godot` in the Godot editor:

```bash
cargo build -p dodge-the-creeps
```


## Engine and library versions

Demos are written to work with **latest stable** Godot version (last official release), and last `master` version of godot-rust.
We generally try to update this repo within a few days or weeks.

We additionally run CI with newer in-dev versions, but that support is best-effort. Demos do not provide compatibility with older Godot
versions, as the projects need migration and this would prevent us from showcasing newer versions. godot-rust itself however offers reliable
support for older versions, see [Compatibility and Stability][book-compatibility].

If you're interested in GDScript demos for Godot itself, check out [godot-demo-projects].


## Asset credits

| Demo | Asset | Author | License |
|---|---|---|---|
| Dodge the Creeps | Godot project | KidsCanCode | [MIT](dodge-the-creeps/godot/LICENSE) |
| Dodge the Creeps | Images ("Abstract Platformer") | [Kenney](https://www.kenney.nl/assets/abstract-platformer) | CC0 1.0 |
| Dodge the Creeps | Font (Xolonium) | Severin Meyer | [OFL 1.1](dodge-the-creeps/godot/fonts/LICENSE.txt) |
| Dodge the Creeps, Squash the Creeps | Music ("House In a Forest Loop") | [HorrorPen](https://opengameart.org/content/loop-house-in-a-forest) | [CC-BY 3.0](http://creativecommons.org/licenses/by/3.0/) |
| Squash the Creeps | 3D models, materials | [Godot Engine contributors](https://github.com/godotengine/godot-demo-projects/tree/master/3d/squash_the_creeps) | [MIT](https://github.com/godotengine/godot-demo-projects/blob/master/LICENSE.md) |
| Squash the Creeps | Font (Montserrat) | The Montserrat Project Authors | [OFL 1.1](squash-the-creeps/godot/fonts/LICENSE.txt) |
| Net Pong | Godot project | [Godot Engine contributors](https://github.com/godotengine/godot-demo-projects/tree/master/networking/multiplayer_pong) | [MIT](https://github.com/godotengine/godot-demo-projects/blob/master/LICENSE.md) |
| Net Pong | Rust project template | [Asdrome](https://github.com/asdrome/rust-template-godot) | [MIT](net-pong/LICENSE) |
| Net Pong | godot-rust Ferris icon | godot-rust | [CC BY-NC-SA 4.0](https://github.com/godot-rust/assets/blob/master/asset-licenses.md) |


## Contributions

If you would like to contribute a demo project, please open an issue **before** submitting a big pull request.
Keep in mind that this repo is not a collection of user projects, but an educational resource to complement
the book and API docs of the library. Therefore, demos need to follow certain standards regarding code quality,
documentation and maintainability. But don't worry, if you open an issue, we can guide you through! 🙂

Like the library, all contributions are subject to the [Mozilla Public License 2.0][mpl].


[Main repo]: https://github.com/godot-rust/gdext
[API Docs]: https://godot-rust.github.io/docs/gdext
[Sponsor]: https://github.com/sponsors/Bromeon
[Website]: https://godot-rust.github.io
[Book]: https://godot-rust.github.io/book
[mpl]: https://www.mozilla.org/en-US/MPL
[book-compatibility]: https://godot-rust.github.io/book/toolchain/compatibility.html
[godot-demo-projects]: https://github.com/godotengine/godot-demo-projects
