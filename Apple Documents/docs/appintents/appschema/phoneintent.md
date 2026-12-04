---
title: "AppSchema.PhoneIntent"
path: /documentation/appintents/appschema/phoneintent
url: https://developer.apple.com/documentation/appintents/appschema/phoneintent
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.PhoneIntent

*Protocol*

Identifies intent schemas in the phone domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol PhoneIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`startCall`](phoneintent/startcall.md) — An intent schema that starts a call to a person, handle, or named group.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)

## See Also

### Actions

- [`startCall`](phoneintent/startcall.md) — An intent schema that starts a call to a person, handle, or named group.
