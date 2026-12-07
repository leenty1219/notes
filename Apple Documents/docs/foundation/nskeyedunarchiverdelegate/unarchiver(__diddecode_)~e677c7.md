---
title: "unarchiver(_:didDecode:)"
path: /documentation/foundation/nskeyedunarchiverdelegate/unarchiver(_:diddecode:)
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiverdelegate/unarchiver(_:diddecode:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# unarchiver(_:didDecode:)

*Instance Method*

Informs the delegate that a given object has been decoded.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func unarchiver(_ unarchiver: NSKeyedUnarchiver, didDecode object: consuming Any?) -> Any?
```

## Parameters

- `unarchiver`: An unarchiver for which the receiver is the delegate.
- `object`: The object that has been decoded. `object` may be `nil`.

## Return Value

The object to use in place of `object`. The delegate can either return `object` or return a different object to replace the decoded one. In apps using ARC, the delegate should only return `nil` if `object` itself is `nil`. In apps not using ARC, the delegate can return `nil` to indicate that the decoded value is unchanged—that is, `object` will be decoded.

## Discussion

This method is called after `object` has been sent [`init(coder:)`](../nscoding/init(coder_)~4dd5ba.md) and [`awakeAfter(using:)`](../../objectivec/nsobject-swift.class/awakeafter(using_)~8e42ec.md).

The delegate may use this method to keep track of the decoded objects.

## See Also

### Decoding Objects

- [`unarchiver(_:cannotDecodeObjectOfClassName:originalClasses:)`](unarchiver(__cannotdecodeobjectofclassname_originalclasses_)~61ec65.md) — Informs the delegate that the class with a given name is not available during decoding.
- [`unarchiver(_:willReplace:with:)`](unarchiver(__willreplace_with_)~b3221d.md) — Informs the delegate that one object is being substituted for another.
