---
title: "NSFileCoordinator.ReadingOptions"
path: /documentation/foundation/nsfilecoordinator/readingoptions
url: https://developer.apple.com/documentation/foundation/nsfilecoordinator/readingoptions
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSFileCoordinator.ReadingOptions

*Structure*

Options to use when reading the contents or attributes of a file or directory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct ReadingOptions
```

## Topics

### Constants

- [`withoutChanges`](readingoptions/withoutchanges.md)
- [`resolvesSymbolicLink`](readingoptions/resolvessymboliclink.md)
- [`immediatelyAvailableMetadataOnly`](readingoptions/immediatelyavailablemetadataonly.md) — Specify this constant if you want to read an item’s metadata without triggering a download.
- [`forUploading`](readingoptions/foruploading.md) — Specify this content when reading an item for the purpose of uploading its contents.

### Initializers

- [`init(rawValue:)`](readingoptions/init(rawvalue_)~856649.md) — Instantiates a reading option using an unsigned integer.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`NSFileCoordinator.WritingOptions`](writingoptions.md) — Options to use when changing the contents or attributes of a file or directory.
