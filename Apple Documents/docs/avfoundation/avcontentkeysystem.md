---
title: "AVContentKeySystem"
path: /documentation/avfoundation/avcontentkeysystem
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysystem
kind: struct
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# AVContentKeySystem

*Structure*

A key-delivery method for a content key session.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
struct AVContentKeySystem
```

## Topics

### Key-delivery methods

- [`fairPlayStreaming`](avcontentkeysystem/fairplaystreaming.md) — A method of key delivery that uses FairPlay Streaming.
- [`clearKey`](avcontentkeysystem/clearkey.md) — A method of key delivery that uses a clear key system.
- [`authorizationToken`](avcontentkeysystem/authorizationtoken.md) — A method of key delivery that uses a token to authorize playback.

### Initializers

- [`init(rawValue:)`](avcontentkeysystem/init(rawvalue_)~856649.md) — Creates a content key system with a string value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting the session

- [`keySystem`](avcontentkeysession/keysystem.md) — The type of key system used to retrieve keys.
- [`storageURL`](avcontentkeysession/storageurl.md) — A URL that points to a writable storage directory.
