---
title: "openExtensionsSettings(forIdentifiers:completionHandler:)"
path: /documentation/safariservices/sfsafarisettings/openextensionssettings(foridentifiers:completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafarisettings/openextensionssettings(foridentifiers:completionhandler:)
kind: method
module: Safari Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+"
---

# openExtensionsSettings(forIdentifiers:completionHandler:)

*Type Method*

Presents the extensions pane from Safari Settings.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+

```swift
class func openExtensionsSettings(forIdentifiers extensionIdentifiers: [String], completionHandler: (@MainActor @Sendable ((any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
class func openExtensionsSettings(forIdentifiers extensionIdentifiers: [String]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

## Parameters

- `extensionIdentifiers`: An array of extension identifiers. If the value is a single identifier, Settings opens to that extension’s detail view. If you specify multiple identifiers, Settings opens to the Safari Extensions pane with the specified extensions selected.
- `completionHandler`: A block the system calls after the operation completes, with an optional error parameter.

  - **error**: `nil` if Safari Extensions Settings opens successfully; otherwise, an error that indicates the reason for the failure.

## Discussion

The method returns an error unless you call it while your app is in the foreground.
