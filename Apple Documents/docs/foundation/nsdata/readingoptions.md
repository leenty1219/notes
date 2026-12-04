---
title: "NSData.ReadingOptions"
path: /documentation/foundation/nsdata/readingoptions
url: https://developer.apple.com/documentation/foundation/nsdata/readingoptions
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSData.ReadingOptions

*Structure*

Options for methods used to read data objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct ReadingOptions
```

## Topics

### Initializers

- [`init(rawValue:)`](readingoptions/init(rawvalue_)~856649.md)

### Constants

- [`mappedIfSafe`](readingoptions/mappedifsafe.md) — A hint indicating the file should be mapped into virtual memory, if possible and safe.
- [`uncached`](readingoptions/uncached.md) — A hint indicating the file should not be stored in the file-system caches.
- [`alwaysMapped`](readingoptions/alwaysmapped.md) — Hint to map the file in if possible.

### Legacy Constants

- [`dataReadingMapped`](readingoptions/datareadingmapped.md) — Deprecated name for [`mappedIfSafe`](readingoptions/mappedifsafe.md). *(deprecated)*
- [`mappedRead`](readingoptions/mappedread.md) — Deprecated name for [`dataReadingMapped`](readingoptions/datareadingmapped.md). *(deprecated)*
- [`uncachedRead`](readingoptions/uncachedread.md) — Deprecated name for [`uncached`](readingoptions/uncached.md). *(deprecated)*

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

### Reading Data from a File

- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a data object with the content of the file at a given path.
- [`init(contentsOfFile:options:)`](init(contentsoffile_options_)~061d9e.md) — Initializes a data object with the content of the file at a given path.
- [`init(contentsOfMappedFile:)`](init(contentsofmappedfile_)~5875a7.md) — Initializes a data object with the contents of the mapped file specified by a given path. *(deprecated)*
- [`dataWithContentsOfMappedFile(_:)`](datawithcontentsofmappedfile(__)~461aed.md) — Creates a data object from the mapped file at a given path. *(deprecated)*
