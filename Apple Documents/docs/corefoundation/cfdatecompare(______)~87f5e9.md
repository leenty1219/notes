---
title: "CFDateCompare(_:_:_:)"
path: /documentation/corefoundation/cfdatecompare(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdatecompare(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateCompare(_:_:_:)

*Function*

Compares two `CFDate` objects and returns a comparison result.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateCompare(_ theDate: CFDate!, _ otherDate: CFDate!, _ context: UnsafeMutableRawPointer!) -> CFComparisonResult
```

## Parameters

- `theDate`: The date to compare to `otherDate`.
- `otherDate`: The date to compare to `theDate`.
- `context`: Unused. Pass `NULL`.

## Return Value

A [`CFComparisonResult`](cfcomparisonresult.md) value that indicates whether `theDate` is equal to, less than, or greater than `otherDate`.

## See Also

### CFDate Miscellaneous Functions

- [`CFDateCreate(_:_:)`](cfdatecreate(____)~36510b.md) — Creates a `CFDate` object given an absolute time.
- [`CFDateGetAbsoluteTime(_:)`](cfdategetabsolutetime(__)~d54797.md) — Returns a `CFDate` object’s absolute time.
- [`CFDateGetTimeIntervalSinceDate(_:_:)`](cfdategettimeintervalsincedate(____)~9ee458.md) — Returns the number of elapsed seconds between the given `CFDate` objects.
- [`CFDateGetTypeID()`](cfdategettypeid().md) — Returns the type identifier for the `CFDate` opaque type.
