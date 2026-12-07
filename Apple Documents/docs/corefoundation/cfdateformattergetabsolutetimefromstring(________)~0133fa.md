---
title: "CFDateFormatterGetAbsoluteTimeFromString(_:_:_:_:)"
path: /documentation/corefoundation/cfdateformattergetabsolutetimefromstring(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdateformattergetabsolutetimefromstring(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterGetAbsoluteTimeFromString(_:_:_:_:)

*Function*

Returns an absolute time object representing a given string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateFormatterGetAbsoluteTimeFromString(_ formatter: CFDateFormatter!, _ string: CFString!, _ rangep: UnsafeMutablePointer<CFRange>!, _ atp: UnsafeMutablePointer<CFAbsoluteTime>!) -> Bool
```

## Parameters

- `formatter`: The date formatter object to use to parse `string`.
- `string`: The string that contains the time to be parsed.
- `rangep`: Reference to the range within the string specifying the substring to be parsed. If `NULL`, the whole string is parsed. On return, the range that defines the extent of the parse (may be less than the given range).
- `atp`: An absolute time value, returned by reference, that represents `string`. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Return Value

`true` if the string was parsed successfully, otherwise `false`.

## See Also

### Parsing Strings

- [`CFDateFormatterCreateDateFromString(_:_:_:_:)`](cfdateformattercreatedatefromstring(________)~745952.md) — Returns a date object representing a given string.
