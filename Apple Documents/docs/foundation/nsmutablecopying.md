---
title: "NSMutableCopying"
path: /documentation/foundation/nsmutablecopying
url: https://developer.apple.com/documentation/foundation/nsmutablecopying
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMutableCopying

*Protocol*

A protocol that mutable objects adopt to provide functional copies of themselves.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSMutableCopying
```

## Overview

The [`NSMutableCopying`](nsmutablecopying.md) protocol declares a method for providing mutable copies of an object. Only classes that define an “immutable vs. mutable” distinction should adopt this protocol. Classes that don’t define such a distinction should adopt [`NSCopying`](nscopying.md) instead.

[`NSMutableCopying`](nsmutablecopying.md) declares one method, [`mutableCopy(with:)`](nsmutablecopying/mutablecopy(with_)~c79e23.md), but mutable copying is commonly invoked with the convenience method [`mutableCopy()`](../objectivec/nsobject-swift.class/mutablecopy().md). The [`mutableCopy()`](../objectivec/nsobject-swift.class/mutablecopy().md) method is defined for all NSObjects and simply invokes [`mutableCopy(with:)`](nsmutablecopying/mutablecopy(with_)~c79e23.md) with the default zone.

If a subclass inherits [`NSMutableCopying`](nsmutablecopying.md) from its superclass and declares additional instance variables, the subclass has to override [`mutableCopy(with:)`](nsmutablecopying/mutablecopy(with_)~c79e23.md) to properly handle its own instance variables, invoking the superclass’s implementation first.

## Topics

### Copying

- [`mutableCopy(with:)`](nsmutablecopying/mutablecopy(with_)~c79e23.md) — Returns a new instance that’s a mutable copy of the receiver.

## Relationships

### Conforming Types

- [`NSArray`](nsarray.md) — A static ordered collection of objects.
- [`NSAttributedString`](nsattributedstring.md) — A string of text that manages data, layout, and stylistic information for ranges of characters to support rendering.
- [`NSCharacterSet`](nscharacterset.md) — An object representing a fixed set of Unicode character values for use in search operations.
- [`NSCountedSet`](nscountedset.md) — A mutable, unordered collection of distinct objects that may appear more than once in the collection.
- [`NSData`](nsdata.md) — A static byte buffer in memory.
- [`NSDictionary`](nsdictionary.md) — A static collection of objects associated with unique keys.
- [`NSIndexSet`](nsindexset.md) — An immutable collection of unique integer values that represent indexes in another collection.
- [`NSMutableArray`](nsmutablearray.md) — A dynamic ordered collection of objects.
- [`NSMutableAttributedString`](nsmutableattributedstring.md) — A mutable string with associated attributes (such as visual style, hyperlinks, or accessibility data) for portions of its text.
- [`NSMutableCharacterSet`](nsmutablecharacterset.md) — An object representing a mutable set of Unicode character values for use in search operations.
- [`NSMutableData`](nsmutabledata.md) — An object representing a dynamic byte buffer in memory.
- [`NSMutableDictionary`](nsmutabledictionary.md) — A dynamic collection of objects associated with unique keys.
- [`NSMutableIndexSet`](nsmutableindexset.md) — A mutable collection of unique integer values that represent indexes in another collection.
- [`NSMutableOrderedSet`](nsmutableorderedset.md) — A dynamic, ordered collection of unique objects.
- [`NSMutableSet`](nsmutableset.md) — A dynamic unordered collection of unique objects.
- [`NSMutableString`](nsmutablestring.md) — A dynamic plain-text Unicode string object.
- [`NSMutableURLRequest`](nsmutableurlrequest.md) — A mutable URL load request that is independent of protocol or URL scheme.
- [`NSOrderedSet`](nsorderedset.md) — A static, ordered collection of unique objects.
- [`NSPurgeableData`](nspurgeabledata.md) — A mutable data object containing bytes that can be discarded when they’re no longer needed.
- [`NSSet`](nsset.md) — A static, unordered collection of unique objects.
- [`NSString`](nsstring.md) — A static, plain-text Unicode string object.
- [`NSURLRequest`](nsurlrequest.md) — A URL load request that is independent of protocol or URL scheme.

## See Also

### Copying

- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
