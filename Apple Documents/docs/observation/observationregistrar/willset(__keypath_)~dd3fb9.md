---
title: "willSet(_:keyPath:)"
path: /documentation/observation/observationregistrar/willset(_:keypath:)
url: https://developer.apple.com/documentation/observation/observationregistrar/willset(_:keypath:)
kind: method
module: Observation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# willSet(_:keyPath:)

*Instance Method*

A property observation called before setting the value of the subject.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func willSet<Subject, Member>(_ subject: Subject, keyPath: KeyPath<Subject, Member>) where Subject : Observable
```

## Parameters

- `subject`: An instance of an observable type.
- `keyPath`: The key path of an observed property.

## See Also

### Receiving change notifications

- [`didSet(_:keyPath:)`](didset(__keypath_)~d14d20.md) — A property observation called after setting the value of the subject.
