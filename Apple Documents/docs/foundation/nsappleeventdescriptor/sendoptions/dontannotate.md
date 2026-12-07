---
title: "dontAnnotate"
path: /documentation/foundation/nsappleeventdescriptor/sendoptions/dontannotate
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/sendoptions/dontannotate
kind: property
module: Foundation
platforms: "macOS 10.11+"
---

# dontAnnotate

*Type Property*

Don’t automatically add any sandbox or other annotations to the event.

**Availability:** macOS 10.11+

```swift
static var dontAnnotate: NSAppleEventDescriptor.SendOptions { get }
```

## See Also

### Constants

- [`alwaysInteract`](alwaysinteract.md) — Server should always interact with user where appropriate.
- [`canInteract`](caninteract.md) — Server may try to interact with user.
- [`canSwitchLayer`](canswitchlayer.md) — Interaction may switch layer.
- [`defaultOptions`](defaultoptions.md) — The default options: wait for reply and allow interaction.
- [`dontExecute`](dontexecute.md) — Don’t execute this event; used for recording.
- [`dontRecord`](dontrecord.md) — Don’t record this event.
- [`neverInteract`](neverinteract.md) — Server should not interact with user.
- [`noReply`](noreply.md) — Sender doesn’t want a reply to event.
- [`queueReply`](queuereply.md) — Sender wants a reply but won’t wait.
- [`waitForReply`](waitforreply.md) — Sender wants a reply and will wait.
