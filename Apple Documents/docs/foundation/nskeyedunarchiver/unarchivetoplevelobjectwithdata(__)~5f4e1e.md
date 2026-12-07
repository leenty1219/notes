---
title: "unarchiveTopLevelObjectWithData(_:)"
path: /documentation/foundation/nskeyedunarchiver/unarchivetoplevelobjectwithdata(_:)
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/unarchivetoplevelobjectwithdata(_:)
kind: method
module: Foundation
platforms: "iOS 9.0+ (deprecated 12.0), iPadOS 9.0+ (deprecated 12.0), Mac Catalyst 9.0+ (deprecated 12.0), macOS 10.11+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+, watchOS 2.0+ (deprecated 5.0), Swift 4.0+"
---

# unarchiveTopLevelObjectWithData(_:)

*Type Method*

Decodes a previously-archived object graph, and returns the root object.

**Availability:** iOS 9.0+ (deprecated 12.0), iPadOS 9.0+ (deprecated 12.0), Mac Catalyst 9.0+ (deprecated 12.0), macOS 10.11+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+, watchOS 2.0+ (deprecated 5.0), Swift 4.0+

```swift
@nonobjc class func unarchiveTopLevelObjectWithData(_ data: Data) throws -> Any?
```

## Parameters

- `data`: An object graph previously encoded by [`NSKeyedArchiver`](../nskeyedarchiver.md).

## Return Value

The unarchived object, or `nil` if an error occurred.

## Discussion

This method throws an error if `data` does not contain valid keyed data.

## See Also

### Unarchiving Data

- [`unarchivedObject(ofClass:from:)`](unarchivedobject(ofclass_from_)~386a85.md) — Decodes a previously-archived object graph, and returns the root object as the specified type.
- [`unarchivedObject(ofClasses:from:)`](unarchivedobject(ofclasses_from_)-b9t5~ae85a2.md) — Decodes a previously-archived object graph, returning the root object as one of the specified classes.
- [`unarchivedObject(ofClasses:from:)`](unarchivedobject(ofclasses_from_)-3h32t~2a7807.md) — Decodes a previously-archived object graph, returning the root object as one of the specified classes.
- [`requiresSecureCoding`](requiressecurecoding.md) — Indicates whether the receiver requires all unarchived classes to conform to [`NSSecureCoding`](../nssecurecoding.md).
- [`unarchiveObject(with:)`](unarchiveobject(with_)~18cc91.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` and stored in a given `NSData` object. *(deprecated)*
- [`unarchiveObject(withFile:)`](unarchiveobject(withfile_)~bc8d41.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` written to the file at a given path. *(deprecated)*
