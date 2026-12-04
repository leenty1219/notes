---
title: "AVContentAuthorizationStatus.notPossible"
path: /documentation/avfoundation/avcontentauthorizationstatus/notpossible
url: https://developer.apple.com/documentation/avfoundation/avcontentauthorizationstatus/notpossible
kind: case
module: AVFoundation
platforms: "macOS 10.7+"
---

# AVContentAuthorizationStatus.notPossible

*Case*

The last call to request content authorization couldn’t be completed in a non-recoverable way.

**Availability:** macOS 10.7+

```swift
case notPossible
```

## Discussion

This status is returned when the call can’t be completed, for example, a newer version of iTunes is required.

## See Also

### Content authorization statuses

- [`AVContentAuthorizationStatus.unknown`](unknown.md) — The content authorization content request hasn’t completed.
- [`AVContentAuthorizationStatus.completed`](completed.md) — The last completed call to request content authorization completed.
- [`AVContentAuthorizationStatus.cancelled`](cancelled.md) — The last call to request content authorization was cancelled by the user.
- [`AVContentAuthorizationStatus.timedOut`](timedout.md) — The last call to request content authorization was cancelled because the timeout interval was reached.
- [`AVContentAuthorizationStatus.busy`](busy.md) — The last call to request content authorization couldn’t be completed because another asset is currently attempting authorization.
- [`AVContentAuthorizationStatus.notAvailable`](notavailable.md) — The last call to request content authorization couldn’t be completed because there was no known mechanism by which to attempt authorization.
