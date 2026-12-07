---
title: "BADownload.State"
path: /documentation/backgroundassets/badownload/state-swift.enum
url: https://developer.apple.com/documentation/backgroundassets/badownload/state-swift.enum
kind: enum
module: Background Assets
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# BADownload.State

*Enumeration*

Constants that indicate the state of a download.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
enum State
```

## Topics

### Download states

- [`BADownload.State.created`](state-swift.enum/created.md) — A state that indicates a created download.
- [`BADownload.State.waiting`](state-swift.enum/waiting.md) — A state that indicates a download is waiting to execute.
- [`BADownload.State.downloading`](state-swift.enum/downloading.md) — A state that indicates a download is in progress.
- [`BADownload.State.finished`](state-swift.enum/finished.md) — A state that indicates a finished download.
- [`BADownload.State.failed`](state-swift.enum/failed.md) — A state that indicates a failed download.

### Initializers

- [`init(rawValue:)`](state-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the current state

- [`state`](state-swift.property.md) — The current state of the download.
