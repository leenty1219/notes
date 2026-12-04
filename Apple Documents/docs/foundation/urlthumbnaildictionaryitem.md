---
title: "URLThumbnailDictionaryItem"
path: /documentation/foundation/urlthumbnaildictionaryitem
url: https://developer.apple.com/documentation/foundation/urlthumbnaildictionaryitem
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLThumbnailDictionaryItem

*Structure*

Possible keys for the [`thumbnailDictionaryKey`](urlresourcekey/thumbnaildictionarykey.md) dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct URLThumbnailDictionaryItem
```

## Topics

### Creating a Thumbnail Dictionary Key

- [`init(_:)`](urlthumbnaildictionaryitem/init(__)~00a2b9.md) — Creates a thumbnail dictionary item key from the provided constant string.
- [`init(rawValue:)`](urlthumbnaildictionaryitem/init(rawvalue_)~856649.md) — Creates a thumbnail dictionary item key from the provided raw value string.

### Constants

- [`NSThumbnail1024x1024SizeKey`](urlthumbnaildictionaryitem/nsthumbnail1024x1024sizekey.md) — A 1024 x 1024 pixel thumbnail as a `UIImage` on iOS or an `NSImage` in macOS. *(deprecated)*

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Thumbnail keys

- [`thumbnailKey`](urlresourcekey/thumbnailkey.md) — All thumbnails as a single NSImage (read-write). *(deprecated)*
- [`thumbnailDictionaryKey`](urlresourcekey/thumbnaildictionarykey.md) — A dictionary of NSImage/UIImage objects keyed by size (read-write). See [`URLThumbnailDictionaryItem`](urlthumbnaildictionaryitem.md) for a list of possible keys. *(deprecated)*
