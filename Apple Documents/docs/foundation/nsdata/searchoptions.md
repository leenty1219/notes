---
title: "NSData.SearchOptions"
path: /documentation/foundation/nsdata/searchoptions
url: https://developer.apple.com/documentation/foundation/nsdata/searchoptions
kind: struct
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSData.SearchOptions

*Structure*

Options for method used to search data objects.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct SearchOptions
```

## Overview

These options are used with the [`range(of:options:in:)`](range(of_options_in_)~c2a8b9.md) method.

## Topics

### Initializers

- [`init(rawValue:)`](searchoptions/init(rawvalue_)~856649.md)

### Constants

- [`backwards`](searchoptions/backwards.md) — Search from the end of the data object.
- [`anchored`](searchoptions/anchored.md) — Search is limited to start (or end, if searching backwards) of the data object.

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

### Finding Data

- [`subdata(with:)`](subdata(with_)~5b186a.md) — Returns a new data object containing the data object’s bytes that fall within the limits specified by a given range.
- [`range(of:options:in:)`](range(of_options_in_)~c2a8b9.md) — Finds and returns the range of the first occurrence of the given data, within the given range, subject to given options.
