---
title: "customCommand(requestFlags:customCommandCode:customRequestParameters:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/customcommand(requestflags:customcommandcode:customrequestparameters:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/customcommand(requestflags:customcommandcode:customrequestparameters:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# customCommand(requestFlags:customCommandCode:customRequestParameters:completionHandler:)

*Instance Method*

Sends a custom command (0xA0 to 0xDF command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func customCommand(requestFlags flags: NFCISO15693RequestFlag, customCommandCode: Int, customRequestParameters: Data, completionHandler: @escaping @Sendable (Data, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func customCommand(requestFlags flags: NFCISO15693RequestFlag, customCommandCode: Int, customRequestParameters: Data) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Discussion

This method inserts the [`icManufacturerCode`](icmanufacturercode.md) after the command byte before appending the `customRequestParameters` when constructing the data packet that the method sends to the tag.
