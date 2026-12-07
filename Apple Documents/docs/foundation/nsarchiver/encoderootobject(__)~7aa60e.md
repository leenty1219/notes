---
title: "encodeRootObject(_:)"
path: /documentation/foundation/nsarchiver/encoderootobject(_:)
url: https://developer.apple.com/documentation/foundation/nsarchiver/encoderootobject(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# encodeRootObject(_:)

*Instance Method*

Archives a given object along with all the objects to which it is connected.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
func encodeRootObject(_ rootObject: Any)
```

## Parameters

- `rootObject`: The root object of the object graph to archive.

## Discussion

If any object is encountered more than once while traversing the graph, it is encoded only once, but the multiple references to it are stored. (See [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i) for more information.)

This message must not be sent more than once to a given `NSArchiver` object; an `NSInvalidArgumentException` is raised if a root object has already been encoded. If you need to encode multiple object graphs, therefore, don’t attempt to reuse an `NSArchiver` instance; instead, create a new one for each graph.

## See Also

### Archiving data

- [`archivedData(withRootObject:)`](archiveddata(withrootobject_)~fb3537.md) — Returns a data object containing the encoded form of the object graph whose root object is given. *(deprecated)*
- [`archiveRootObject(_:toFile:)`](archiverootobject(__tofile_)~3c8130.md) — Creates a temporary instance of `NSArchiver` and archives an object graph by encoding it into a data object and writing the resulting data object to a specified file. *(deprecated)*
- [`encodeConditionalObject(_:)`](encodeconditionalobject(__)~195da2.md) — Conditionally archives a given object. *(deprecated)*
