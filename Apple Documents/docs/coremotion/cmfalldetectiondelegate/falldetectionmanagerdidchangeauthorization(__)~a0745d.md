---
title: "fallDetectionManagerDidChangeAuthorization(_:)"
path: /documentation/coremotion/cmfalldetectiondelegate/falldetectionmanagerdidchangeauthorization(_:)
url: https://developer.apple.com/documentation/coremotion/cmfalldetectiondelegate/falldetectionmanagerdidchangeauthorization(_:)
kind: method
module: Core Motion
platforms: "watchOS 7.2+"
---

# fallDetectionManagerDidChangeAuthorization(_:)

*Instance Method*

Indicates the fall detection authorization status changed.

**Availability:** watchOS 7.2+

```swift
optional func fallDetectionManagerDidChangeAuthorization(_ fallDetectionManager: CMFallDetectionManager)
```

## Parameters

- `fallDetectionManager`: The fall detection manager for the event.

## Discussion

The system calls this method after the fall detection authorization status changes. Check the fall detection manager’s [`authorizationStatus`](../cmfalldetectionmanager/authorizationstatus.md) property to determine the current status.
