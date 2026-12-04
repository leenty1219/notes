---
title: "activate"
path: /documentation/appintents/appschema/assistantintent/activate
url: https://developer.apple.com/documentation/appintents/appschema/assistantintent/activate
kind: property
module: App Intents
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+"
---

# activate

*Instance Property*

The app intent conforms to the schema for launching your voice-based conversational app from the side button on iPhone in Japan.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+

```swift
var activate: some AppSchemaIntent { get }
```

## Mentioned in

- [Launching your voice-based conversational app from the side button of iPhone](../../launching-your-voice-based-conversational-app-from-the-side-button-of-iphone.md)

## Overview

Functionality provided by the `activate` schema API is only available on iPhone in Japan and requires the [`Side Button Access`](../../../bundleresources/entitlements/com.apple.developer.side-button-access.allow.md) entitlement. During development, install your provisioning profile on your iPhone test device to test the functionality. For a production device, the country or region of your Apple Account must be set to Japan, and you must physically be located in Japan. For additional information, refer to [Launching your voice-based conversational app from the side button of iPhone](../../launching-your-voice-based-conversational-app-from-the-side-button-of-iphone.md).

## See Also

### Actions

- [`AppSchema.AssistantIntent`](../assistantintent.md) — Assistant schema conformance for app intents that offer support for the side button on iPhone in Japan.
