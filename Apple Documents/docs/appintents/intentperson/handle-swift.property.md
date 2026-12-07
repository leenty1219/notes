---
title: "handle"
path: /documentation/appintents/intentperson/handle-swift.property
url: https://developer.apple.com/documentation/appintents/intentperson/handle-swift.property
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# handle

*Instance Property*

The primary `Handle` used to contact this `IntentPerson`

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
var handle: IntentPerson.Handle?
```

## See Also

### Getting identifying information

- [`aliases`](aliases.md) — Other secondary `Handle`s used to contact this `IntentPerson`, if any
- [`isMe`](isme.md) — Whether this `IntentPerson` represents the owner of the device
- [`image`](image.md) — An image representing this `IntentPerson`
- [`IntentPerson.Handle`](handle-swift.struct.md) — A type that describes a single way to contact a person.
- [`IntentPerson.ParameterMode`](parametermode.md) — The type of interface to show when someone chooses a parameter that contains information about a person.
