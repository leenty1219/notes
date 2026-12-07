---
title: "CombineIdentifier"
path: /documentation/combine/combineidentifier
url: https://developer.apple.com/documentation/combine/combineidentifier
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CombineIdentifier

*Structure*

A unique identifier for identifying publisher streams.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CombineIdentifier
```

## Overview

To conform to [`CustomCombineIdentifierConvertible`](customcombineidentifierconvertible.md) in a [`Subscription`](subscription.md) or [`Subject`](subject.md) that you implement as a structure, create an instance of [`CombineIdentifier`](combineidentifier.md) as follows:

```swift
let combineIdentifier = CombineIdentifier()
```

## Topics

### Creating a Combine identifier

- [`init()`](combineidentifier/init().md) — Creates a unique Combine identifier.
- [`init(_:)`](combineidentifier/init(__)~00a2b9.md) — Creates a Combine identifier, using the bit pattern of the provided object.

### Providing a description

- [`description`](combineidentifier/description.md) — A textual representation of this instance.

## Relationships

### Conforms To

- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Debugging Identifiers

- [`CustomCombineIdentifierConvertible`](customcombineidentifierconvertible.md) — A protocol for uniquely identifying publisher streams.
