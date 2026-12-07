---
title: "CFDateGetAbsoluteTime(_:)"
path: /documentation/corefoundation/cfdategetabsolutetime(_:)
url: https://developer.apple.com/documentation/corefoundation/cfdategetabsolutetime(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateGetAbsoluteTime(_:)

*Function*

Returns a `CFDate` object’s absolute time.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateGetAbsoluteTime(_ theDate: CFDate!) -> CFAbsoluteTime
```

## Parameters

- `theDate`: The date to examine.

## Return Value

The absolute time of `theDate`.

## Discussion

Absolute time is measured in seconds relative to the absolute reference date of Jan 1 2001 00:00:00 GMT. A positive value represents a date after the reference date, a negative value represents a date before it. For example, the absolute time -32940326 is equivalent to December 16th, 1999 at 17:54:34.

## See Also

### CFDate Miscellaneous Functions

- [`CFDateCompare(_:_:_:)`](cfdatecompare(______)~87f5e9.md) — Compares two `CFDate` objects and returns a comparison result.
- [`CFDateCreate(_:_:)`](cfdatecreate(____)~36510b.md) — Creates a `CFDate` object given an absolute time.
- [`CFDateGetTimeIntervalSinceDate(_:_:)`](cfdategettimeintervalsincedate(____)~9ee458.md) — Returns the number of elapsed seconds between the given `CFDate` objects.
- [`CFDateGetTypeID()`](cfdategettypeid().md) — Returns the type identifier for the `CFDate` opaque type.
