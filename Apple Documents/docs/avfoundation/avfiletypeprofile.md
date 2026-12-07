---
title: "AVFileTypeProfile"
path: /documentation/avfoundation/avfiletypeprofile
url: https://developer.apple.com/documentation/avfoundation/avfiletypeprofile
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVFileTypeProfile

*Structure*

File type profiles for streaming formats.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVFileTypeProfile
```

## Topics

### File type profiles

- [`mpeg4AppleHLS`](avfiletypeprofile/mpeg4applehls.md) — A file type profile for Apple HTTP Live Streaming.
- [`mpeg4CMAFCompliant`](avfiletypeprofile/mpeg4cmafcompliant.md) — A file type profile that complies with the Common Media Application Format (CMAF).

### Initializers

- [`init(rawValue:)`](avfiletypeprofile/init(rawvalue_)~856649.md) — Creates a file type profile from its raw string value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### File types

- [`AVFileType`](avfiletype.md) — The uniform type identifiers for various file formats.
