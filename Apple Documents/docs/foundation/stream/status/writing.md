---
title: "Stream.Status.writing"
path: /documentation/foundation/stream/status/writing
url: https://developer.apple.com/documentation/foundation/stream/status/writing
kind: case
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Stream.Status.writing

*Case*

Data is being written to the stream. This status would be returned if code on another thread were to call [`streamStatus`](../streamstatus.md) on the stream while a [`write(_:maxLength:)`](../../outputstream/write(__maxlength_)~67d4c4.md) call ([`OutputStream`](../../outputstream.md)) was in progress.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case writing
```

## See Also

### Enumeration Cases

- [`Stream.Status.atEnd`](atend.md) — There is no more data to read, or no more data can be written to the stream. When this status is returned, the stream is in a “non-blocking” mode and no data are available.
- [`Stream.Status.closed`](closed.md) — The stream is closed ([`close()`](../close().md) has been called on it).
- [`Stream.Status.error`](error.md) — The remote end of the connection can’t be contacted, or the connection has been severed for some other reason.
- [`Stream.Status.notOpen`](notopen.md) — The stream is not open for reading or writing. This status is returned before the underlying call to open a stream but after it’s been created.
- [`Stream.Status.open`](open.md) — The stream is open, but no reading or writing is occurring.
- [`Stream.Status.opening`](opening.md) — The stream is in the process of being opened for reading or for writing. For network streams, this status might include the time after the stream was opened, but while network DNS resolution is happening.
- [`Stream.Status.reading`](reading.md) — Data is being read from the stream. This status would be returned if code on another thread were to call [`streamStatus`](../streamstatus.md) on the stream while a [`read(_:maxLength:)`](../../inputstream/read(__maxlength_)~f7c3f6.md) ca...
