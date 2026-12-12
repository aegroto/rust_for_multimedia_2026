# Rust in mainstream multimedia projects

- **Cloudflare Image Resizing:** Uses the Rust encoder [`rav1e`][rav1e]
  to [serve resized images][cloudflare-avif] in the AV1 Image File
  Format (AVIF).
- **GStreamer:** Ships [Rust plugins][gst-122] for multimedia pipelines.
  [`rav1enc`][rav1enc] encodes AOMedia Video 1 (AV1), and
  [`whipclientsink`][whip] sends live streams to a WebRTC-HTTP Ingestion
  Protocol (WHIP) endpoint.
- **Firefox:** Uses [`mp4parse`][mp4parse] to read MP4 track metadata.
  The parser is the first Rust component to ship in [Firefox 48][firefox-rust].
- **Chromium image decoding:** Uses [`image-png`][png-adoption] to show
  PNGs before they finish downloading and [`CrabbyAvif`][chromium-avif]
  to parse AVIF containers before passing the AV1 bitstream to `dav1d`.
- **Chrome and Firefox:** Use the Rust decoder [`jxl-rs`][jxl-rs] for
  JPEG XL images in [Chrome 155][chrome-jxl] and [Firefox 158][firefox-jxl].
- **Chromium audio decoding:** Uses the Rust library
  [`Symphonia`][symphonia] by default for [FLAC, MP3, pulse-code
  modulation (PCM) and Vorbis][chromium-audio].
- **Android:** Offers a Rust decoder for Advanced Audio Coding (AAC) and
  `Symphonia` decoders for FLAC and MP3. These [in-process decoders][android-audio]
  let apps decode audio without sending buffers to a separate process.
- **Signal:** Uses a [Rust media server][signal-calls] to forward
  encrypted audio and video packets between group call participants.
- **Discord:** Uses Rust to [capture and encode screen video][discord-rust]
  for Go Live screen sharing.
- **`rav1d`:** [Ports the `dav1d` AV1 decoder to Rust][rav1d] while keeping
  its assembly routines and C interface.
- **[`rust-av`][rust-av]:** Hosts multimedia tools such as
  [`Av1an`][av1an], which splits a video into scenes and adjusts encoding
  quality per scene.
- **FFmpeg:** Calls the Rust encoder through [`librav1e`][ff-rav1e].
  Rust applications can call FFmpeg libraries through the
  [*ffmpeg-next*][ffmpeg-next] crate.

[rav1e]: https://github.com/xiph/rav1e
[cloudflare-avif]: https://blog.cloudflare.com/generate-avif-images-with-image-resizing/#adoption-of-av1-and-avif
[gst-122]: https://gstreamer.freedesktop.org/releases/1.22/
[rav1enc]: https://gstreamer.freedesktop.org/documentation/rav1e/index.html
[whip]: https://gstreamer.freedesktop.org/documentation/rswebrtc/whipclientsink.html
[mp4parse]: https://github.com/mozilla/mp4parse-rust
[firefox-rust]: https://www.firefox.com/en-US/firefox/48.0/releasenotes/
[png-adoption]: https://blog.image-rs.org/2026/06/18/png-adoption.html
[chromium-avif]: https://microsoftedge.github.io/edgevr/posts/Rustifying-Image-Codecs-in-Chromium/
[jxl-rs]: https://github.com/libjxl/jxl-rs
[chrome-jxl]: https://developer.chrome.com/blog/jpeg-xl-in-chrome
[firefox-jxl]: https://www.firefox.com/en-US/firefox/158.0/releasenotes/
[symphonia]: https://github.com/pdeljanov/Symphonia
[chromium-audio]: https://github.com/chromium/chromium/commit/5199f217b4939190c6e23b094b08a45fef9dc0db
[android-audio]: https://developer.android.com/media/platform/in-process-codecs
[signal-calls]: https://signal.org/blog/how-to-build-encrypted-group-calls/
[discord-rust]: https://discord.com/blog/why-discord-is-switching-from-go-to-rust
[rav1d]: https://www.memorysafety.org/blog/porting-c-to-rust-for-av1/
[rust-av]: https://github.com/rust-av
[av1an]: https://github.com/rust-av/Av1an
[ff-rav1e]: https://ffmpeg.org/ffmpeg-codecs.html#librav1e
[ffmpeg-next]: https://docs.rs/ffmpeg-next/latest/ffmpeg_next/
[canny]: https://github.com/aegroto/rust_for_multimedia_2023/blob/90b47fe57707c97de3c21b4e8254affbf342875e/examples/canny.rs#L15-L60
[pariter]: https://github.com/aegroto/rust_for_multimedia_2023/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/helpers/mod.rs#L27-L34
