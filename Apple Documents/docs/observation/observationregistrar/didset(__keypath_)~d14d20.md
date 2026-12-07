---
title: "didSet(_:keyPath:)"
path: /documentation/observation/observationregistrar/didset(_:keypath:)
url: https://developer.apple.com/documentation/observation/observationregistrar/didset(_:keypath:)
kind: method
module: Observation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# didSet(_:keyPath:)

*Instance Method*

A property observation called after setting the value of the subject.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func didSet<Subject, Member>(_ subject: Subject, keyPath: KeyPath<Subject, Member>) where Subject : Observable
```

## Parameters

- `subject`: An instance of an observable type.
- `keyPath`: The key path of an observed property.

## See Also

### Receiving change notifications

- [`willSet(_:keyPath:)`](willset(__keypath_)~dd3fb9.md) — A property observation called before setting the value of the subject.
