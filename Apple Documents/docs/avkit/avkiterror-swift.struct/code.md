---
title: "AVKitError.Code"
path: /documentation/avkit/avkiterror-swift.struct/code
url: https://developer.apple.com/documentation/avkit/avkiterror-swift.struct/code
kind: enum
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# AVKitError.Code

*Enumeration*

Constants that identify framework error codes.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
enum Code
```

## Topics

### Creating an error code

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

### Error codes

- [`AVKitError.Code.unknown`](code/unknown.md) — An unknown error.
- [`AVKitError.Code.contentRatingUnknown`](code/contentratingunknown.md) — The media content rating is missing or unrecognized.
- [`AVKitError.Code.contentDisallowedByPasscode`](code/contentdisallowedbypasscode.md) — A restriction disallows access to this content, but the user can override the restriction by entering the device passcode.
- [`AVKitError.Code.pictureInPictureStartFailed`](code/pictureinpicturestartfailed.md) — The system failed to start Picture in Picture.
- [`AVKitError.Code.contentDisallowedByProfile`](code/contentdisallowedbyprofile.md) — An installed profile restricts access to this content.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`AVKitErrorDomain`](../avkiterrordomain.md) — The domain of errors the framework generates.
- [`AVKitError`](../avkiterror-swift.struct.md) — A structure that represents a framework error.
- [Error constants](../error-constants.md) — Error code constants for framework operations.
