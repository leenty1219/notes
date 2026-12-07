---
title: "arrayWithContentsOfURL:"
path: /documentation/foundation/nsarray/arraywithcontentsofurl:
url: https://developer.apple.com/documentation/foundation/nsarray/arraywithcontentsofurl:
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# arrayWithContentsOfURL:

*Type Method*

Creates and returns an array containing the contents specified by a given URL.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```occ
+ (NSArray<id> *) arrayWithContentsOfURL:(NSURL *) url;
```

## Parameters

- `url`: The location of a file containing a string representation of an array produced by the `writeToURL:atomically:` method.

## Return Value

An array containing the contents specified by `aURL`. Returns `nil` if the location can’t be opened or if the contents of the location can’t be parsed into an array.

## Discussion

The array representation at the location identified by `aURL` must contain only property list objects (`NSString`, `NSData`, `NSArray`, or `NSDictionary` objects). The objects contained by this array are immutable, even if the array is mutable.
