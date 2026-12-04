---
title: "archiveRootObject(_:toFile:)"
path: /documentation/foundation/nsarchiver/archiverootobject(_:tofile:)
url: https://developer.apple.com/documentation/foundation/nsarchiver/archiverootobject(_:tofile:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# archiveRootObject(_:toFile:)

*Type Method*

Creates a temporary instance of `NSArchiver` and archives an object graph by encoding it into a data object and writing the resulting data object to a specified file.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
class func archiveRootObject(_ rootObject: Any, toFile path: String) -> Bool
```

## Parameters

- `rootObject`: The root object of the object graph to archive.
- `path`: The location of the file into which to write the archive.

## Return Value

[`true`](../../swift/true.md) if the archive was written successfully, otherwise [`false`](../../swift/false.md).

## Discussion

This convenience method invokes [`archivedData(withRootObject:)`](archiveddata(withrootobject_)~fb3537.md) to get the encoded data, and then sends that data object the message [`write(toFile:atomically:)`](../nsdata/write(tofile_atomically_)~b6f42a.md), using `path` for the first argument and [`true`](../../swift/true.md) for the second.

The archived data should be retrieved from the archive by an [`NSUnarchiver`](../nsunarchiver.md) object.

## See Also

### Related Documentation

- [`write(toFile:atomically:)`](../nsdata/write(tofile_atomically_)~b6f42a.md) — Writes the data object’s bytes to the file specified by a given path.

### Archiving data

- [`archivedData(withRootObject:)`](archiveddata(withrootobject_)~fb3537.md) — Returns a data object containing the encoded form of the object graph whose root object is given. *(deprecated)*
- [`encodeRootObject(_:)`](encoderootobject(__)~7aa60e.md) — Archives a given object along with all the objects to which it is connected. *(deprecated)*
- [`encodeConditionalObject(_:)`](encodeconditionalobject(__)~195da2.md) — Conditionally archives a given object. *(deprecated)*
