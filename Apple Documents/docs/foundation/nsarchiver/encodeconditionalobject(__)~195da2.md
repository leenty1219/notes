---
title: "encodeConditionalObject(_:)"
path: /documentation/foundation/nsarchiver/encodeconditionalobject(_:)
url: https://developer.apple.com/documentation/foundation/nsarchiver/encodeconditionalobject(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# encodeConditionalObject(_:)

*Instance Method*

Conditionally archives a given object.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
func encodeConditionalObject(_ object: Any?)
```

## Parameters

- `object`: The object to archive.

## Discussion

This method overrides the superclass implementation to allow `object` to be encoded only if it is also encoded unconditionally by another object in the object graph. Conditional encoding lets you encode one part of a graph detached from the rest. (See [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i) for more information.)

This method should be invoked only from within an [`encode(with:)`](../nscoding/encode(with_)~108736.md) method. If `object` is `nil`, the `NSArchiver` object encodes it unconditionally as `nil`. This method raises an `NSInvalidArgumentException` if no root object has been encoded.

## See Also

### Archiving data

- [`archivedData(withRootObject:)`](archiveddata(withrootobject_)~fb3537.md) — Returns a data object containing the encoded form of the object graph whose root object is given. *(deprecated)*
- [`archiveRootObject(_:toFile:)`](archiverootobject(__tofile_)~3c8130.md) — Creates a temporary instance of `NSArchiver` and archives an object graph by encoding it into a data object and writing the resulting data object to a specified file. *(deprecated)*
- [`encodeRootObject(_:)`](encoderootobject(__)~7aa60e.md) — Archives a given object along with all the objects to which it is connected. *(deprecated)*
