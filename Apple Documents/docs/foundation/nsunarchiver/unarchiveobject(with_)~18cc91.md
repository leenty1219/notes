---
title: "unarchiveObject(with:)"
path: /documentation/foundation/nsunarchiver/unarchiveobject(with:)
url: https://developer.apple.com/documentation/foundation/nsunarchiver/unarchiveobject(with:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# unarchiveObject(with:)

*Type Method*

Decodes and returns the object archived in a given `NSData` object.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
class func unarchiveObject(with data: Data) -> Any?
```

## Parameters

- `data`: An `NSData` object that contains an archive created using `NSArchiver`.

## Return Value

The object, or object graph, that was archived in `data`. Returns `nil` if `data` cannot be unarchived.

## Discussion

This method invokes [`init(forReadingWith:)`](init(forreadingwith_)~5bd537.md) and [`decodeObject()`](../nscoder/decodeobject().md) to create a temporary `NSUnarchiver` object that decodes the object. If the archived object is the root of a graph of objects, the entire graph is unarchived.

## See Also

### Related Documentation

- [`encodeRootObject(_:)`](../nsarchiver/encoderootobject(__)~7aa60e.md) — Archives a given object along with all the objects to which it is connected. *(deprecated)*

### Decoding objects

- [`unarchiveObject(withFile:)`](unarchiveobject(withfile_)~bc8d41.md) — Decodes and returns the object archived in the file `path`. *(deprecated)*
