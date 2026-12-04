---
title: "access(_:keyPath:)"
path: /documentation/observation/observationregistrar/access(_:keypath:)
url: https://developer.apple.com/documentation/observation/observationregistrar/access(_:keypath:)
kind: method
module: Observation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# access(_:keyPath:)

*Instance Method*

Registers access to a specific property for observation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func access<Subject, Member>(_ subject: Subject, keyPath: KeyPath<Subject, Member>) where Subject : Observable
```

## Parameters

- `subject`: An instance of an observable type.
- `keyPath`: The key path of an observed property.

## See Also

### Identifying transactional access

- [`withMutation(of:keyPath:_:)`](withmutation(of_keypath___)~589c90.md) — Identifies mutations to the transactions registered for observers.
