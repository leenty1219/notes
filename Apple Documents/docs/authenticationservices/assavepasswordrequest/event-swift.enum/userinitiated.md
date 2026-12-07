---
title: "ASSavePasswordRequest.Event.userInitiated"
path: /documentation/authenticationservices/assavepasswordrequest/event-swift.enum/userinitiated
url: https://developer.apple.com/documentation/authenticationservices/assavepasswordrequest/event-swift.enum/userinitiated
kind: case
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+"
---

# ASSavePasswordRequest.Event.userInitiated

*Case*

The save event that occurs when a user has expressly stated they wish to save the credential.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+

```swift
case userInitiated
```

## Discussion

The expected behavior is to save “new” or “updated” credentials.

Providers may request any additional information from the user necessary to support the save operation.
