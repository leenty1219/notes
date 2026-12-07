---
title: "NSWhoseSpecifier.SubelementIdentifier"
path: /documentation/foundation/nswhosespecifier/subelementidentifier
url: https://developer.apple.com/documentation/foundation/nswhosespecifier/subelementidentifier
kind: enum
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSWhoseSpecifier.SubelementIdentifier

*Enumeration*

`NSWhoseSpecifier` uses these constants to specify sub-elements within the collection of objects being tested that pass the specifier’s test.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
enum SubelementIdentifier
```

## Overview

These constants are used by [`startSubelementIdentifier`](startsubelementidentifier.md), [`startSubelementIdentifier`](startsubelementidentifier.md), [`endSubelementIdentifier`](endsubelementidentifier.md), and [`endSubelementIdentifier`](endsubelementidentifier.md).

## Topics

### Constants

- [`NSWhoseSpecifier.SubelementIdentifier.indexSubelement`](subelementidentifier/indexsubelement.md) — An element at a given index that meets the specifier test.
- [`NSWhoseSpecifier.SubelementIdentifier.everySubelement`](subelementidentifier/everysubelement.md) — Every element that meets the specifier test.
- [`NSWhoseSpecifier.SubelementIdentifier.middleSubelement`](subelementidentifier/middlesubelement.md) — The middle element that meets the specifier test.
- [`NSWhoseSpecifier.SubelementIdentifier.randomSubelement`](subelementidentifier/randomsubelement.md) — Any element that meets the specifier test.
- [`NSWhoseSpecifier.SubelementIdentifier.noSubelement`](subelementidentifier/nosubelement.md) — No sub-element met the specifier test. Valid only for specifying the end sub-element.; that is, there is no end, so consider all elements.

### Initializers

- [`init(rawValue:)`](subelementidentifier/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
