---
title: "Local"
path: /documentation/regexbuilder/local
url: https://developer.apple.com/documentation/regexbuilder/local
kind: struct
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# Local

*Structure*

A regex component that represents an atomic group.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct Local<Output>
```

## Overview

An atomic group opens a local backtracking scope which, upon successful exit, discards any remaining backtracking points from within the scope.

## Topics

### Initializers

- [`init(_:)`](local/init(__)-190tm~f3f872.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-1pqmw~63ec24.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-1z8ep~5286ab.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-2682m~31c8d9.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-3bh2x~c6c420.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-3igqu~4d8e3a.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-3s7fi~6e59d4.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-53gbl~0a74a2.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-54x6o~0d41d3.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-5xekw~b680df.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-6dp02~b11d5d.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-75o5i~597436.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-7an8x~5e7b7d.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-7b0cb~646bfb.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-7c8wv~425c87.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-7o3al~e62f05.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-8bmi6~f2a78c.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-8hppy~99be6b.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-8i5e6~6bb178.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-8nf0w~d299ed.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-8xd9f~806379.md) — Creates an atomic group with the given regex component.
- [`init(_:)`](local/init(__)-anqj~cb6494.md) — Creates an atomic group with the given regex component.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`RegexComponent`](../swift/regexcomponent.md) — A type that represents a regular expression.

## See Also

### Quantifiers

- [`One`](one.md) — A regex component that matches exactly one occurrence of its underlying component.
- [`Optionally`](optionally.md) — A regex component that matches zero or one occurrences of its underlying component.
- [`ZeroOrMore`](zeroormore.md) — A regex component that matches zero or more occurrences of its underlying component.
- [`OneOrMore`](oneormore.md) — A regex component that matches one or more occurrences of its underlying component.
- [`Repeat`](repeat.md) — A regex component that matches a selectable number of occurrences of its underlying component.
