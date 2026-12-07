---
title: "withMutation(of:keyPath:_:)"
path: /documentation/observation/observationregistrar/withmutation(of:keypath:_:)
url: https://developer.apple.com/documentation/observation/observationregistrar/withmutation(of:keypath:_:)
kind: method
module: Observation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# withMutation(of:keyPath:_:)

*Instance Method*

Identifies mutations to the transactions registered for observers.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func withMutation<Subject, Member, T>(of subject: Subject, keyPath: KeyPath<Subject, Member>, _ mutation: () throws -> T) rethrows -> T where Subject : Observable
```

## Parameters

- `subject`: An instance of an observable type.
- `keyPath`: The key path of an observed property.

## Discussion

This method calls [`willSet(_:keyPath:)`](willset(__keypath_)~dd3fb9.md) before the mutation. Then it calls [`didSet(_:keyPath:)`](didset(__keypath_)~d14d20.md) after the mutation.

## See Also

### Identifying transactional access

- [`access(_:keyPath:)`](access(__keypath_)~5eaaa0.md) — Registers access to a specific property for observation.
