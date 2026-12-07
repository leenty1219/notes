---
title: "environment(_:stateDidChangeFromOldState:)"
path: /documentation/localauthentication/laenvironment/observer/environment(_:statedidchangefromoldstate:)
url: https://developer.apple.com/documentation/localauthentication/laenvironment/observer/environment(_:statedidchangefromoldstate:)
kind: method
module: Local Authentication
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# environment(_:stateDidChangeFromOldState:)

*Instance Method*

Called when there has been a change in the environment.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
optional func environment(_ environment: LAEnvironment, stateDidChangeFromOldState oldState: LAEnvironment.State)
```

## Parameters

- `oldState`: The old environment state (before update)

## Discussion

Invoked on a queue private to LocalAuthentication framework. At the moment of invocation of this method, @c LAEnvironment.state already contains the new updated state.
