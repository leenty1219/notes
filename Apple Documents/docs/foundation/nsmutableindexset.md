---
title: "NSMutableIndexSet"
path: /documentation/foundation/nsmutableindexset
url: https://developer.apple.com/documentation/foundation/nsmutableindexset
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMutableIndexSet

*Class*

A mutable collection of unique integer values that represent indexes in another collection.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSMutableIndexSet
```

## Overview

In Swift, this type bridges to [`IndexSet`](indexset.md); use [`NSMutableIndexSet`](nsmutableindexset.md) when you need reference semantics or other Foundation-specific behavior.

The [`NSMutableIndexSet`](nsmutableindexset.md) class represents a mutable collection of unique unsigned integers, known as *indexes* because of the way they are used. This collection is referred to as a *mutable index set*. The inclusive range of valid indexes is `0...(NSNotFound - 1)`; trying to use indexes outside this range is invalid.

The values in a mutable index set are always sorted, so the order in which values are added is irrelevant.

Do not subclass the [`NSMutableIndexSet`](nsmutableindexset.md) class.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`IndexSet`](indexset.md) structure, which bridges to the [`NSMutableIndexSet`](nsmutableindexset.md) class and its immutable superclass, [`NSIndexSet`](nsindexset.md). For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Adding Indexes

- [`add(_:)`](nsmutableindexset/add(__)-6dtkj~847655.md) — Adds an index  to the receiver.
- [`add(_:)`](nsmutableindexset/add(__)-6zmti~718a96.md) — Adds the indexes in an index set to the receiver.
- [`add(in:)`](nsmutableindexset/add(in_)~ad0fb9.md) — Adds the indexes in an index range to the receiver.

### Removing Indexes

- [`remove(_:)`](nsmutableindexset/remove(__)-5li0r~00b725.md) — Removes an index from the receiver.
- [`remove(_:)`](nsmutableindexset/remove(__)-196u2~2fb61b.md) — Removes the indexes in an index set from the receiver.
- [`removeAllIndexes()`](nsmutableindexset/removeallindexes().md) — Removes the receiver’s indexes.
- [`remove(in:)`](nsmutableindexset/remove(in_)~2ae036.md) — Removes the indexes in an index range from the receiver.

### Shifting Index Groups

- [`shiftIndexesStarting(at:by:)`](nsmutableindexset/shiftindexesstarting(at_by_)~93382d.md) — Shifts a group of indexes to the left or the right within the receiver.

## Relationships

### Inherits From

- [`NSIndexSet`](nsindexset.md) — An immutable collection of unique integer values that represent indexes in another collection.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
