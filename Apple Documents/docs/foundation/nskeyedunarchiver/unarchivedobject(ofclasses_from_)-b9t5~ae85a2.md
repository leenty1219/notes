---
title: "unarchivedObject(ofClasses:from:)"
path: /documentation/foundation/nskeyedunarchiver/unarchivedobject(ofclasses:from:)-b9t5
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/unarchivedobject(ofclasses:from:)-b9t5
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# unarchivedObject(ofClasses:from:)

*Type Method*

Decodes a previously-archived object graph, returning the root object as one of the specified classes.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class func unarchivedObject(ofClasses classes: Set<AnyHashable>, from data: Data) throws -> Any
```

## Parameters

- `classes`: A set of classes, at least one of which the root object should conform to.
- `data`: An object graph previously encoded by [`NSKeyedArchiver`](../nskeyedarchiver.md).

## Return Value

The decoded root of the object graph, as an instance of one of the specified classes, or `nil` if an error occurred.

## Discussion

This method produces an error if data does not contain valid keyed data.

> **Important**
>
>  Make sure you have adopted [`NSSecureCoding`](../nssecurecoding.md) in the types you decode. If any call to a `decode`-prefixed method fails, the default [`decodingFailurePolicy`](decodingfailurepolicy.md) sets the error rather than throwing an exception. In this case, the current and all subsequent decode calls return `0` or `nil`.

## See Also

### Unarchiving Data

- [`unarchiveTopLevelObjectWithData(_:)`](unarchivetoplevelobjectwithdata(__)~5f4e1e.md) — Decodes a previously-archived object graph, and returns the root object.
- [`unarchivedObject(ofClass:from:)`](unarchivedobject(ofclass_from_)~386a85.md) — Decodes a previously-archived object graph, and returns the root object as the specified type.
- [`unarchivedObject(ofClasses:from:)`](unarchivedobject(ofclasses_from_)-3h32t~2a7807.md) — Decodes a previously-archived object graph, returning the root object as one of the specified classes.
- [`requiresSecureCoding`](requiressecurecoding.md) — Indicates whether the receiver requires all unarchived classes to conform to [`NSSecureCoding`](../nssecurecoding.md).
- [`unarchiveObject(with:)`](unarchiveobject(with_)~18cc91.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` and stored in a given `NSData` object. *(deprecated)*
- [`unarchiveObject(withFile:)`](unarchiveobject(withfile_)~bc8d41.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` written to the file at a given path. *(deprecated)*
