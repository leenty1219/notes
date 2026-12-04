---
title: "One"
path: /documentation/regexbuilder/one
url: https://developer.apple.com/documentation/regexbuilder/one
kind: struct
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# One

*Structure*

A regex component that matches exactly one occurrence of its underlying component.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct One<Output>
```

## Topics

### Initializers

- [`init(_:)`](one/init(__)~00a2b9.md) — Creates a regex component that matches the given component exactly once.

## Relationships

### Conforms To

- [`RegexComponent`](../swift/regexcomponent.md) — A type that represents a regular expression.

## See Also

### Quantifiers

- [`Optionally`](optionally.md) — A regex component that matches zero or one occurrences of its underlying component.
- [`ZeroOrMore`](zeroormore.md) — A regex component that matches zero or more occurrences of its underlying component.
- [`OneOrMore`](oneormore.md) — A regex component that matches one or more occurrences of its underlying component.
- [`Repeat`](repeat.md) — A regex component that matches a selectable number of occurrences of its underlying component.
- [`Local`](local.md) — A regex component that represents an atomic group.
