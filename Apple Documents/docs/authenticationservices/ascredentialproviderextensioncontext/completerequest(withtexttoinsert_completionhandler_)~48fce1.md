---
title: "completeRequest(withTextToInsert:completionHandler:)"
path: /documentation/authenticationservices/ascredentialproviderextensioncontext/completerequest(withtexttoinsert:completionhandler:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderextensioncontext/completerequest(withtexttoinsert:completionhandler:)
kind: method
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+"
---

# completeRequest(withTextToInsert:completionHandler:)

*Instance Method*

Provides the user-selected text.

**Availability:** iOS 18.0+, iPadOS 18.0+

```swift
func completeRequest(withTextToInsert text: String, completionHandler: (@Sendable (Bool) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func completeRequest(withTextToInsert text: String) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `text`: The text to insert.
- `completionHandler`: Optional work that the extension performs as a background-priority task after the request completes. The `expired` parameter is `YES` if the system prematurely terminates a previous non-expiration invocation of the `completionHandler`.

## Overview

At some point after you call this method, the system dismisses the associated view controller.
