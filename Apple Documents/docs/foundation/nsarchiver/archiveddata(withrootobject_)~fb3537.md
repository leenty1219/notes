---
title: "archivedData(withRootObject:)"
path: /documentation/foundation/nsarchiver/archiveddata(withrootobject:)
url: https://developer.apple.com/documentation/foundation/nsarchiver/archiveddata(withrootobject:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# archivedData(withRootObject:)

*Type Method*

Returns a data object containing the encoded form of the object graph whose root object is given.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
class func archivedData(withRootObject rootObject: Any) -> Data
```

## Parameters

- `rootObject`: The root object of the object graph to archive.

## Return Value

A data object containing the encoded form of the object graph whose root object is `rootObject`.

## Discussion

This method invokes [`init(forWritingWith:)`](init(forwritingwith_)~5047bd.md) and [`encodeRootObject(_:)`](encoderootobject(__)~7aa60e.md) to create a temporary archiver that encodes the object graph.

## See Also

### Related Documentation

- [`init(forWritingWith:)`](init(forwritingwith_)~5047bd.md) — Returns an archiver, initialized to encode stream and version information into a given mutable data object. *(deprecated)*

### Archiving data

- [`archiveRootObject(_:toFile:)`](archiverootobject(__tofile_)~3c8130.md) — Creates a temporary instance of `NSArchiver` and archives an object graph by encoding it into a data object and writing the resulting data object to a specified file. *(deprecated)*
- [`encodeRootObject(_:)`](encoderootobject(__)~7aa60e.md) — Archives a given object along with all the objects to which it is connected. *(deprecated)*
- [`encodeConditionalObject(_:)`](encodeconditionalobject(__)~195da2.md) — Conditionally archives a given object. *(deprecated)*
