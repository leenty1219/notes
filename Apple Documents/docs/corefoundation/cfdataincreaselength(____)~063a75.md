---
title: "CFDataIncreaseLength(_:_:)"
path: /documentation/corefoundation/cfdataincreaselength(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdataincreaselength(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDataIncreaseLength(_:_:)

*Function*

Increases the length of a CFMutableData object’s internal byte buffer, zero-filling the extension to the buffer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDataIncreaseLength(_ theData: CFMutableData!, _ extraLength: CFIndex)
```

## Parameters

- `theData`: A CFMutableData object. If you pass an immutable CFData object, the behavior is not defined.
- `extraLength`: The number of bytes by which to increase the byte buffer.

## Discussion

This function increases the length of a CFMutableData object’s underlying byte buffer to a new size, initializing the new bytes to `0`.

## See Also

### Modifying a Mutable Data Object

- [`CFDataAppendBytes(_:_:_:)`](cfdataappendbytes(______)~dba852.md) — Appends the bytes from a byte buffer to the contents of a CFData object.
- [`CFDataDeleteBytes(_:_:)`](cfdatadeletebytes(____)~2dc10a.md) — Deletes the bytes in a CFMutableData object within a specified range.
- [`CFDataReplaceBytes(_:_:_:_:)`](cfdatareplacebytes(________)~8359c4.md) — Replaces those bytes in a CFMutableData object that fall within a specified range with other bytes.
- [`CFDataSetLength(_:_:)`](cfdatasetlength(____)~598a70.md) — Resets the length of a CFMutableData object’s internal byte buffer.
