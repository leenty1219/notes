---
title: "RemoteCallArgument"
path: /documentation/distributed/remotecallargument
url: https://developer.apple.com/documentation/distributed/remotecallargument
kind: struct
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# RemoteCallArgument

*Structure*

Represents an argument passed to a distributed call target.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct RemoteCallArgument<Value>
```

## Topics

### Initializers

- [`init(label:name:value:)`](remotecallargument/init(label_name_value_)~1dd3b6.md)

### Instance Properties

- [`effectiveLabel`](remotecallargument/effectivelabel.md) — The effective label of this argument. This reflects the semantics of call sites of function declarations without explicit label definitions in Swift.
- [`label`](remotecallargument/label.md) — The “argument label” of the argument. The label is the name visible name used in external calls made to this target, e.g. for `func hello(label name: String)` it is `label`.
- [`name`](remotecallargument/name.md) — The internal name of parameter this argument is accessible as in the function body. It is not part of the functions API and may change without breaking the target identifier.
- [`value`](remotecallargument/value.md) — The value of the argument being passed to the call. As `RemoteCallArgument` is always used in conjunction with `recordArgument` and populated by the compiler, this Value will generally conform to a distributed actor system’s `Serializati...

## See Also

### Remote Calls

- [`RemoteCallTarget`](remotecalltarget.md) — Represents a ‘target’ of a distributed call, such as a `distributed func` or `distributed` computed property. Identification schemes may vary between systems, and are subject to evolution.
- [`DistributedTargetInvocationEncoder`](distributedtargetinvocationencoder.md) — Used to encode an invocation of a distributed target (method or computed property).
- [`DistributedTargetInvocationDecoder`](distributedtargetinvocationdecoder.md) — Decoder that must be provided to `executeDistributedTarget` and is used by the Swift runtime to decode arguments of the invocation.
- [`DistributedTargetInvocationResultHandler`](distributedtargetinvocationresulthandler.md) — Protocol a distributed invocation execution’s result handler.
