---
title: "CFDataReplaceBytes(_:_:_:_:)"
path: /documentation/corefoundation/cfdatareplacebytes(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdatareplacebytes(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDataReplaceBytes(_:_:_:_:)

*Function*

Replaces those bytes in a CFMutableData object that fall within a specified range with other bytes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDataReplaceBytes(_ theData: CFMutableData!, _ range: CFRange, _ newBytes: UnsafePointer<UInt8>!, _ newLength: CFIndex)
```

## Parameters

- `theData`: A CFMutableData object. If you pass an immutable CFData object, the behavior is not defined.
- `range`: The range of bytes (that is, the starting byte and the number of bytes from that point) to delete from `theData`’s byte buffer.
- `newBytes`: A pointer to the buffer containing the replacement bytes.
- `newLength`: The number of bytes in the byte buffer `newBytes`.

## See Also

### Modifying a Mutable Data Object

- [`CFDataAppendBytes(_:_:_:)`](cfdataappendbytes(______)~dba852.md) — Appends the bytes from a byte buffer to the contents of a CFData object.
- [`CFDataDeleteBytes(_:_:)`](cfdatadeletebytes(____)~2dc10a.md) — Deletes the bytes in a CFMutableData object within a specified range.
- [`CFDataIncreaseLength(_:_:)`](cfdataincreaselength(____)~063a75.md) — Increases the length of a CFMutableData object’s internal byte buffer, zero-filling the extension to the buffer.
- [`CFDataSetLength(_:_:)`](cfdatasetlength(____)~598a70.md) — Resets the length of a CFMutableData object’s internal byte buffer.
