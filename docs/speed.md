# Speed

How a change keeps the output moving. Read this before work that plays media, copies files, or paints the output.

Output is what the audience sees. The operator is the person. Ao vivo is the code's name for the monitor in the operator window that shows the output. Aparência da letra is the template. Roteiro is the run order. Congelar is freeze (F5). Background is the image or video behind the slide text.

## 1. The window thread paints and takes input

The window thread paints and takes input. It does not decode media, copy files, import a folder, probe a video, build thumbnails, or copy a full frame of pixels.

## 2. One playing file, one picture

One playing file is decoded once and stored once. The output, Ao vivo, and any other component sample that picture. A second component is another draw, not another player. A preview of a file that is already playing samples the live picture. A fade may play the outgoing video and the incoming video, and no more.

## 3. A frame does not lay out the window

A new video frame changes the output and Ao vivo only. So a frame must not make the operator window do work: what the roteiro, the song graph, the library and the slide list need is computed when it changes, not per frame, and nothing asks for a repaint "just in case". egui still lays the whole operator window out to repaint Ao vivo. That cost leaves the projector's path only when the output has its own thread (`docs/research/thread-isolation-plan.md`, B3 to B5).

## 4. An unchanged slide is not shaped again

An unchanged slide is not shaped again. egui keeps a layout for as long as every pass of that window asks for the same one, so put nothing that moves (opacity, time) in the `LayoutJob`. Changing the slide, the aparência da letra, the output size, or the words shapes it again.

## 5. The library lock is a short write

The library lock is held only for the short database write. File bytes are read and copied without that lock: use `Library::import_media_shared` and `Library::import_folder_shared`, through `app/imports.rs`.

## 6. A worker reports; the window polls

A worker reports success or failure on a channel. The window thread polls. It does not wait on the worker. A failure becomes a notice. It does not freeze the output and it does not bring the process down.

## 7. Dropping a player does not join on the window thread

Dropping a player does not join its threads on the window thread. The threads are joined elsewhere, and libmpv is destroyed only after they have exited.

## 8. Pixels reach the GPU from the thread that made them

A video's render thread writes its frames into a wgpu texture (`app/video_texture.rs`), and the background worker does the same with a large still (`app/still_texture.rs`). The window thread only points an egui handle at that texture. Handing a large `ColorImage` to `load_texture` copies all of it on the window thread.

This libmpv renders with software or OpenGL only, and eframe uses wgpu. So mpv decodes on the GPU with copy-back (`hwdec=auto-copy-safe`).

## 9. Congelar, the background, and the slide preview

Congelar holds the last picture. A live video keeps its sound. A background keeps its playhead across a slide change. The slide preview stays on the still thumbnail.

## 10. Still

A widget's rectangle never depends on its state or content. Only colours animate.
