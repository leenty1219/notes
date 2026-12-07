---
title: "CFDataAppendBytes(_:_:_:)"
path: /documentation/corefoundation/cfdataappendbytes(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdataappendbytes(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDataAppendBytes(_:_:_:)

*Function*

Appends the bytes from a byte buffer to the contents of a CFData object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDataAppendBytes(_ theData: CFMutableData!, _ bytes: UnsafePointer<UInt8>!, _ length: CFIndex)
```

## Parameters

- `theData`: A CFMutableData object. If you pass an immutable CFData object, the behavior is not defined.
- `bytes`: A pointer to the buffer of bytes to be added to `theData`.
- `length`: The number of bytes in the byte buffer `bytes`.

## See Also

### Modifying a Mutable Data Object

- [`CFDataDeleteBytes(_:_:)`](cfdatadeletebytes(____)~2dc10a.md) — Deletes the bytes in a CFMutableData object within a specified range.
- [`CFDataReplaceBytes(_:_:_:_:)`](cfdatareplacebytes(________)~8359c4.md) — Replaces those bytes in a CFMutableData object that fall within a specified range with other bytes.
- [`CFDataIncreaseLength(_:_:)`](cfdataincreaselength(____)~063a75.md) — Increases the length of a CFMutableData object’s internal byte buffer, zero-filling the extension to the buffer.
- [`CFDataSetLength(_:_:)`](cfdatasetlength(____)~598a70.md) — Resets the length of a CFMutableData object’s internal byte buffer.
