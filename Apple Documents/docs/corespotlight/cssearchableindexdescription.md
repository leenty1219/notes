---
title: "CSSearchableIndexDescription"
path: /documentation/corespotlight/cssearchableindexdescription
url: https://developer.apple.com/documentation/corespotlight/cssearchableindexdescription
kind: class
module: Core Spotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# CSSearchableIndexDescription

*Class*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
class CSSearchableIndexDescription
```

## Topics

### Creating the index description

- [`init(coder:)`](cssearchableindexdescription/init(coder_)~4dd5ba.md)

### Describing the Spotlight index

- [`protectionClass`](cssearchableindexdescription/protectionclass.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Indexes

- [Generating summary and priority data for indexed items](generating-summary-and-priority-data-for-indexed-items.md) — Summarize mail, message, and audio transcripts or assess the priority of mail and messages using Spotlight and Apple Intelligence.
- [`CSSearchableIndex`](cssearchableindex.md) — An on-device index for your app’s searchable content.
- [`CSSearchableIndexDelegate`](cssearchableindexdelegate.md) — A protocol that defines methods a delegate object or app extension uses to handle communication from the on-device index.
