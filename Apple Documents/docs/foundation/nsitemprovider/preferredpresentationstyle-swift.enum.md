---
title: "NSItemProvider.PreferredPresentationStyle"
path: /documentation/foundation/nsitemprovider/preferredpresentationstyle-swift.enum
url: https://developer.apple.com/documentation/foundation/nsitemprovider/preferredpresentationstyle-swift.enum
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSItemProvider.PreferredPresentationStyle

*Enumeration*

The presentation styles that determine how a view shows an item provider’s data.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum PreferredPresentationStyle
```

## Topics

### Presentation Styles

- [`NSItemProvider.PreferredPresentationStyle.unspecified`](preferredpresentationstyle-swift.enum/unspecified.md) — A presentation style indicating that no preferred style is specified.
- [`NSItemProvider.PreferredPresentationStyle.inline`](preferredpresentationstyle-swift.enum/inline.md) — A presentation style indicating that the item provider data should be presented inline.
- [`NSItemProvider.PreferredPresentationStyle.attachment`](preferredpresentationstyle-swift.enum/attachment.md) — A presentation style indicating that the item provider data should be presented as an attachment.

### Initializers

- [`init(rawValue:)`](preferredpresentationstyle-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the provider

- [`preferredPresentationSize`](preferredpresentationsize.md) — The ideal presentation size of the item.
- [`preferredPresentationStyle`](preferredpresentationstyle-swift.property.md) — The preferred style for presenting the item provider’s data.
- [`suggestedName`](suggestedname.md) — The filename to use when writing the provided data to a file on disk.
- [`teamData`](teamdata.md) — The collection of data an app uses to hold private team information during drag and drop.
