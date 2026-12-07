---
title: "AVPlayerItemLegibleOutput.TextStylingResolution"
path: /documentation/avfoundation/avplayeritemlegibleoutput/textstylingresolution-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avplayeritemlegibleoutput/textstylingresolution-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# AVPlayerItemLegibleOutput.TextStylingResolution

*Structure*

A text styling resolution.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
struct TextStylingResolution
```

## Topics

### Text styling options

- [`default`](textstylingresolution-swift.struct/default.md) — The text styling information is the same level of information that AVFoundation uses within a player layer.
- [`sourceAndRulesOnly`](textstylingresolution-swift.struct/sourceandrulesonly.md) — The level of resolution excludes styling provided by the user-level Media Accessibility settings.

### Initializers

- [`init(rawValue:)`](textstylingresolution-swift.struct/init(rawvalue_)~856649.md) — Creates a text styling resolution structure with a string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring text styling

- [`textStylingResolution`](textstylingresolution-swift.property.md) — A string identifier indicating the degree of text styling to be applied to attributed strings vended by the  object.
