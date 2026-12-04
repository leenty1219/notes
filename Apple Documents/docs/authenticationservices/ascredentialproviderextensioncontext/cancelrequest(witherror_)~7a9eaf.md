---
title: "cancelRequest(withError:)"
path: /documentation/authenticationservices/ascredentialproviderextensioncontext/cancelrequest(witherror:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderextensioncontext/cancelrequest(witherror:)
kind: method
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# cancelRequest(withError:)

*Instance Method*

Cancels the request.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
func cancelRequest(withError error: any Error)
```

## Parameters

- `error`: Use an error domain of [`ASExtensionErrorDomain`](../asextensionerrordomain.md) and a code of type [`ASExtensionError.Code`](../asextensionerror/code.md).

## Mentioned in

- [Providing one-time passcodes to AutoFill](../providing-one-time-passcodes-to-autofill.md)

## Discussion

Call this method if the user cancels the action or if a failure occurs. The system dismisses your extension’s view controller automatically.
