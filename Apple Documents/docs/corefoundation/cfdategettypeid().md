---
title: "CFDateGetTypeID()"
path: /documentation/corefoundation/cfdategettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfdategettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateGetTypeID()

*Function*

Returns the type identifier for the `CFDate` opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the CFDate opaque type.

## See Also

### CFDate Miscellaneous Functions

- [`CFDateCompare(_:_:_:)`](cfdatecompare(______)~87f5e9.md) — Compares two `CFDate` objects and returns a comparison result.
- [`CFDateCreate(_:_:)`](cfdatecreate(____)~36510b.md) — Creates a `CFDate` object given an absolute time.
- [`CFDateGetAbsoluteTime(_:)`](cfdategetabsolutetime(__)~d54797.md) — Returns a `CFDate` object’s absolute time.
- [`CFDateGetTimeIntervalSinceDate(_:_:)`](cfdategettimeintervalsincedate(____)~9ee458.md) — Returns the number of elapsed seconds between the given `CFDate` objects.
