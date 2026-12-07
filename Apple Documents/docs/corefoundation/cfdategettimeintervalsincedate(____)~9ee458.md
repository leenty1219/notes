---
title: "CFDateGetTimeIntervalSinceDate(_:_:)"
path: /documentation/corefoundation/cfdategettimeintervalsincedate(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdategettimeintervalsincedate(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateGetTimeIntervalSinceDate(_:_:)

*Function*

Returns the number of elapsed seconds between the given `CFDate` objects.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateGetTimeIntervalSinceDate(_ theDate: CFDate!, _ otherDate: CFDate!) -> CFTimeInterval
```

## Parameters

- `theDate`: The date to compare to `otherDate`.
- `otherDate`: The date to compare to `theDate`.

## Return Value

The number of elapsed seconds between `theDate` and `otherDate`. The result is positive if `theDate` is later than `otherDate`.

## See Also

### CFDate Miscellaneous Functions

- [`CFDateCompare(_:_:_:)`](cfdatecompare(______)~87f5e9.md) — Compares two `CFDate` objects and returns a comparison result.
- [`CFDateCreate(_:_:)`](cfdatecreate(____)~36510b.md) — Creates a `CFDate` object given an absolute time.
- [`CFDateGetAbsoluteTime(_:)`](cfdategetabsolutetime(__)~d54797.md) — Returns a `CFDate` object’s absolute time.
- [`CFDateGetTypeID()`](cfdategettypeid().md) — Returns the type identifier for the `CFDate` opaque type.
