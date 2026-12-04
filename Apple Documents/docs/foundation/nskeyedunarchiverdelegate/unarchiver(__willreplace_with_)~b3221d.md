---
title: "unarchiver(_:willReplace:with:)"
path: /documentation/foundation/nskeyedunarchiverdelegate/unarchiver(_:willreplace:with:)
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiverdelegate/unarchiver(_:willreplace:with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# unarchiver(_:willReplace:with:)

*Instance Method*

Informs the delegate that one object is being substituted for another.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func unarchiver(_ unarchiver: NSKeyedUnarchiver, willReplace object: Any, with newObject: Any)
```

## Parameters

- `unarchiver`: An unarchiver for which the receiver is the delegate.
- `object`: An object in the archive.
- `newObject`: The object with which `unarchiver` will replace `object`.

## Discussion

This method is called even when the delegate itself is doing, or has done, the substitution with [`unarchiver(_:didDecode:)`](unarchiver(__diddecode_)~e677c7.md).

The delegate may use this method if it is keeping track of the encoded or decoded objects.

## See Also

### Decoding Objects

- [`unarchiver(_:cannotDecodeObjectOfClassName:originalClasses:)`](unarchiver(__cannotdecodeobjectofclassname_originalclasses_)~61ec65.md) — Informs the delegate that the class with a given name is not available during decoding.
- [`unarchiver(_:didDecode:)`](unarchiver(__diddecode_)~e677c7.md) — Informs the delegate that a given object has been decoded.
