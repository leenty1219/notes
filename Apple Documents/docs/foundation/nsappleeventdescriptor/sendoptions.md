---
title: "NSAppleEventDescriptor.SendOptions"
path: /documentation/foundation/nsappleeventdescriptor/sendoptions
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/sendoptions
kind: struct
module: Foundation
platforms: "macOS 10.11+"
---

# NSAppleEventDescriptor.SendOptions

*Structure*

**Availability:** macOS 10.11+

```swift
struct SendOptions
```

## Topics

### Constants

- [`alwaysInteract`](sendoptions/alwaysinteract.md) — Server should always interact with user where appropriate.
- [`canInteract`](sendoptions/caninteract.md) — Server may try to interact with user.
- [`canSwitchLayer`](sendoptions/canswitchlayer.md) — Interaction may switch layer.
- [`defaultOptions`](sendoptions/defaultoptions.md) — The default options: wait for reply and allow interaction.
- [`dontAnnotate`](sendoptions/dontannotate.md) — Don’t automatically add any sandbox or other annotations to the event.
- [`dontExecute`](sendoptions/dontexecute.md) — Don’t execute this event; used for recording.
- [`dontRecord`](sendoptions/dontrecord.md) — Don’t record this event.
- [`neverInteract`](sendoptions/neverinteract.md) — Server should not interact with user.
- [`noReply`](sendoptions/noreply.md) — Sender doesn’t want a reply to event.
- [`queueReply`](sendoptions/queuereply.md) — Sender wants a reply but won’t wait.
- [`waitForReply`](sendoptions/waitforreply.md) — Sender wants a reply and will wait.

### Initializers

- [`init(rawValue:)`](sendoptions/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.
