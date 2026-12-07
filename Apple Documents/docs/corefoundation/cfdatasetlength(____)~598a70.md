---
title: "CFDataSetLength(_:_:)"
path: /documentation/corefoundation/cfdatasetlength(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdatasetlength(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDataSetLength(_:_:)

*Function*

Resets the length of a CFMutableData object’s internal byte buffer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDataSetLength(_ theData: CFMutableData!, _ length: CFIndex)
```

## Parameters

- `theData`: A CFMutableData object. If you pass an immutable CFData object, the behavior is not defined.
- `length`: The new size of `theData`’s byte buffer.

## Discussion

This function resets the length of a CFMutableData object’s underlying byte buffer to a new size. If that size is less than the current size, it truncates the excess bytes. If that size is greater than the current size, it zero-fills the extension to the byte buffer.

## See Also

### Modifying a Mutable Data Object

- [`CFDataAppendBytes(_:_:_:)`](cfdataappendbytes(______)~dba852.md) — Appends the bytes from a byte buffer to the contents of a CFData object.
- [`CFDataDeleteBytes(_:_:)`](cfdatadeletebytes(____)~2dc10a.md) — Deletes the bytes in a CFMutableData object within a specified range.
- [`CFDataReplaceBytes(_:_:_:_:)`](cfdatareplacebytes(________)~8359c4.md) — Replaces those bytes in a CFMutableData object that fall within a specified range with other bytes.
- [`CFDataIncreaseLength(_:_:)`](cfdataincreaselength(____)~063a75.md) — Increases the length of a CFMutableData object’s internal byte buffer, zero-filling the extension to the buffer.
