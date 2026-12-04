---
title: "CMBufferQueue.Handlers"
path: /documentation/coremedia/cmbufferqueue/handlers
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/handlers
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueue.Handlers

*Structure*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Handlers
```

## Topics

### Initializers

- [`init(withHandlers:)`](handlers/init(withhandlers_)~9ea226.md)

### Instance Properties

- [`compare`](handlers/compare.md)
- [`dataBecameReadyNotification`](handlers/databecamereadynotification.md)
- [`getDecodeTimeStamp`](handlers/getdecodetimestamp.md)
- [`getDuration`](handlers/getduration.md)
- [`getPresentationTimeStamp`](handlers/getpresentationtimestamp.md)
- [`getSize`](handlers/getsize.md)
- [`isDataReady`](handlers/isdataready.md)

### Type Properties

- [`outputPTSSortedSampleBuffers`](handlers/outputptssortedsamplebuffers.md)
- [`unsortedSampleBuffers`](handlers/unsortedsamplebuffers.md)

### Instance Methods

- [`withHandlers(_:)`](handlers/withhandlers(__)~76a40b.md)

### Structures

- [`CMBufferQueue.Handlers.Builder`](handlers/builder.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CMBufferQueue.Buffers`](buffers-swift.struct.md) — A sequence of `CMBuffer`s.
- [`CMBufferQueue.Error`](error.md)
