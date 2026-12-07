---
title: "ASSavePasswordRequest.Event.generatedPasswordFilled"
path: /documentation/authenticationservices/assavepasswordrequest/event-swift.enum/generatedpasswordfilled
url: https://developer.apple.com/documentation/authenticationservices/assavepasswordrequest/event-swift.enum/generatedpasswordfilled
kind: case
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+"
---

# ASSavePasswordRequest.Event.generatedPasswordFilled

*Case*

A save event that occurs when generated password is filled into a not yet submitted form.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+

```swift
case generatedPasswordFilled
```

## Discussion

The recommended behavior is to save “new” credentials as pending accounts. This event will generally be followed by a userInitiated or formDidDisappear event.

Providers should not request any additional information from the user as that will not be transmitted back to the form.
