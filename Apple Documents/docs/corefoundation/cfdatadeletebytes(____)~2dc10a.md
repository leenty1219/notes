---
title: "CFDataDeleteBytes(_:_:)"
path: /documentation/corefoundation/cfdatadeletebytes(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdatadeletebytes(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDataDeleteBytes(_:_:)

*Function*

Deletes the bytes in a CFMutableData object within a specified range.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDataDeleteBytes(_ theData: CFMutableData!, _ range: CFRange)
```

## Parameters

- `theData`: A CFMutableData object. If you pass an immutable CFData object, the behavior is not defined.
- `range`: The range of bytes (that is, the starting byte and the number of bytes from that point) to delete from `theData`’s byte buffer.

## See Also

### Modifying a Mutable Data Object

- [`CFDataAppendBytes(_:_:_:)`](cfdataappendbytes(______)~dba852.md) — Appends the bytes from a byte buffer to the contents of a CFData object.
- [`CFDataReplaceBytes(_:_:_:_:)`](cfdatareplacebytes(________)~8359c4.md) — Replaces those bytes in a CFMutableData object that fall within a specified range with other bytes.
- [`CFDataIncreaseLength(_:_:)`](cfdataincreaselength(____)~063a75.md) — Increases the length of a CFMutableData object’s internal byte buffer, zero-filling the extension to the buffer.
- [`CFDataSetLength(_:_:)`](cfdatasetlength(____)~598a70.md) — Resets the length of a CFMutableData object’s internal byte buffer.
