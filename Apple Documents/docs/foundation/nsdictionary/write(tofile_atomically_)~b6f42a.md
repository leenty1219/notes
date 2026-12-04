---
title: "write(toFile:atomically:)"
path: /documentation/foundation/nsdictionary/write(tofile:atomically:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/write(tofile:atomically:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# write(toFile:atomically:)

*Instance Method*

Writes a property list representation of the contents of the dictionary to a given path.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func write(toFile path: String, atomically useAuxiliaryFile: Bool) -> Bool
```

## Parameters

- `path`: The path at which to write the file.

  If `path` contains a tilde (~) character, you must expand it with [`expandingTildeInPath`](../nsstring/expandingtildeinpath.md) before invoking this method.
- `useAuxiliaryFile`: A flag that specifies whether the file should be written atomically.

  If `useAuxiliaryFile` is [`true`](../../swift/true.md), the dictionary is written to an auxiliary file, and then the auxiliary file is renamed to `path`. If `useAuxiliaryFile` is [`false`](../../swift/false.md), the dictionary is written directly to `path`. The [`true`](../../swift/true.md) option guarantees that `path`, if it exists at all, won’t be corrupted even if the system should crash during writing.

## Return Value

[`true`](../../swift/true.md) if the file is written successfully, otherwise [`false`](../../swift/false.md).

## Discussion

This method recursively validates that all the contained objects are property list objects (instances of `NSData`, `NSDate`, `NSNumber`, `NSString`, `NSArray`, or `NSDictionary`) before writing out the file, and returns [`false`](../../swift/false.md) if all the objects are not property list objects, since the resultant file would not be a valid property list.

If the dictionary’s contents are all property list objects, the file written by this method can be used to initialize a new dictionary with the class method [`dictionaryWithContentsOfFile:`](dictionarywithcontentsoffile_~6f4b19.md) or the instance method [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md).

If you need greater control over the property list representation, use [`PropertyListSerialization`](../propertylistserialization.md) instead.

For more information about property lists, see [Property List Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/Introduction/Introduction.html#//apple_ref/doc/uid/10000048i).

## See Also

### Storing Dictionaries

- [`write(to:)`](write(to_)~d457d8.md) — Writes a property list representation of the contents of the dictionary to a given URL.
- [`write(to:atomically:)`](write(to_atomically_)~8021e2.md) — Writes a property list representation of the contents of the dictionary to a given URL. *(deprecated)*
