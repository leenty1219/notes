---
title: "NSHashEnumerator"
path: /documentation/foundation/nshashenumerator
url: https://developer.apple.com/documentation/foundation/nshashenumerator
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSHashEnumerator

*Structure*

Allows successive elements of a hash table to be returned each time this structure is passed to [`NSNextHashEnumeratorItem(_:)`](nsnexthashenumeratoritem(__)~ab9329.md).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSHashEnumerator
```

## Overview

The fields of `NSHashEnumerator` are private.

## Topics

### Initializers

- [`init()`](nshashenumerator/init().md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Data Types

- [`NSHashTableCallBacks`](nshashtablecallbacks.md) — Defines a structure that contains the function pointers used to configure behavior of `NSHashTable` with respect to elements within a hash table.
- [`NSHashTableOptions`](nshashtableoptions.md) — Components in a bit-field to specify the behavior of elements in an [`NSHashTable`](nshashtable.md) object.
