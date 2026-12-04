---
title: "CFDateCreate(_:_:)"
path: /documentation/corefoundation/cfdatecreate(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdatecreate(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateCreate(_:_:)

*Function*

Creates a `CFDate` object given an absolute time.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateCreate(_ allocator: CFAllocator!, _ at: CFAbsoluteTime) -> CFDate!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `at`: The absolute time to convert to a CFDate object.

## Return Value

A date object that represents the absolute time `at`.  The caller is responsible for releasing the `CFDate` object using [`CFRelease`](cfrelease.md).

## Discussion

`CFDate` objects must always be created using absolute time. Time intervals are not supported.

## See Also

### CFDate Miscellaneous Functions

- [`CFDateCompare(_:_:_:)`](cfdatecompare(______)~87f5e9.md) — Compares two `CFDate` objects and returns a comparison result.
- [`CFDateGetAbsoluteTime(_:)`](cfdategetabsolutetime(__)~d54797.md) — Returns a `CFDate` object’s absolute time.
- [`CFDateGetTimeIntervalSinceDate(_:_:)`](cfdategettimeintervalsincedate(____)~9ee458.md) — Returns the number of elapsed seconds between the given `CFDate` objects.
- [`CFDateGetTypeID()`](cfdategettypeid().md) — Returns the type identifier for the `CFDate` opaque type.
