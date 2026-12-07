---
title: "AVContentAuthorizationStatus.unknown"
path: /documentation/avfoundation/avcontentauthorizationstatus/unknown
url: https://developer.apple.com/documentation/avfoundation/avcontentauthorizationstatus/unknown
kind: case
module: AVFoundation
platforms: "macOS 10.7+"
---

# AVContentAuthorizationStatus.unknown

*Case*

The content authorization content request hasn’t completed.

**Availability:** macOS 10.7+

```swift
case unknown
```

## See Also

### Content authorization statuses

- [`AVContentAuthorizationStatus.completed`](completed.md) — The last completed call to request content authorization completed.
- [`AVContentAuthorizationStatus.cancelled`](cancelled.md) — The last call to request content authorization was cancelled by the user.
- [`AVContentAuthorizationStatus.timedOut`](timedout.md) — The last call to request content authorization was cancelled because the timeout interval was reached.
- [`AVContentAuthorizationStatus.busy`](busy.md) — The last call to request content authorization couldn’t be completed because another asset is currently attempting authorization.
- [`AVContentAuthorizationStatus.notAvailable`](notavailable.md) — The last call to request content authorization couldn’t be completed because there was no known mechanism by which to attempt authorization.
- [`AVContentAuthorizationStatus.notPossible`](notpossible.md) — The last call to request content authorization couldn’t be completed in a non-recoverable way.
