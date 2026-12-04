---
title: "AppSchema.ReaderEnum"
path: /documentation/appintents/appschema/readerenum
url: https://developer.apple.com/documentation/appintents/appschema/readerenum
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.ReaderEnum

*Protocol*

Identifies enum schemas in the reader domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol ReaderEnum : AppSchema.Kind
```

## Topics

### Instance Properties

- [`documentKind`](readerenum/documentkind.md) — An enum schema for a document kind parameter.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Enum`](enum.md)

## See Also

### Types for static parameters

- [`documentKind`](readerenum/documentkind.md) — An enum schema for a document kind parameter.
