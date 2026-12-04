---
title: "URLRepresentableIntent"
path: /documentation/appintents/urlrepresentableintent
url: https://developer.apple.com/documentation/appintents/urlrepresentableintent
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# URLRepresentableIntent

*Protocol*

An interface you add to an app intent type so the system can handle it like a universal link.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol URLRepresentableIntent : AppIntent
```

## Mentioned in

- [Configuring the runtime behavior of your app intents](configuring-the-runtime-behavior-of-your-app-intents.md)

## Overview

If your app already supports universal links for content, use this protocol to express your app intent types as URLs. When your app intent supports this protocol, the system can use the provided URL to process it. For example, if your app intent supports this protocol and the [`OpenIntent`](openintent.md) protocol, the system opens the contained item by sending the URL to your app’s URL handling code, allowing you to omit the [`perform()`](appintent/perform().md) method in your type. Having a URL representation for your app intent also makes it easier to share its contents with Siri, Shortcuts, and other system features.

> **Important**
>
> This protocol requires your app to support universal links. You can’t use this protocol with a custom URL scheme or other approaches. For information about how to add support for universal links, see [Allowing apps and websites to link to your content](../xcode/allowing-apps-and-websites-to-link-to-your-content.md).

Construct URLs using static text and the content of your app intent’s properties. For information on how to create the URL representation, see [`IntentURLRepresentation`](intenturlrepresentation.md).

## Topics

### Type Aliases

- [`URLRepresentableIntent.URLRepresentation`](urlrepresentableintent/urlrepresentation-swift.typealias.md) — The type that provides the URL for the app intent.

### Type Properties

- [`urlRepresentation`](urlrepresentableintent/urlrepresentation-4fzwq.md) — The URL representation of the app intent.

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`OpenURLIntent`](openurlintent.md) — An app intent that opens one of your universal links and displays its contents.

## See Also

### Universal link navigation

- [`IntentURLRepresentation`](intenturlrepresentation.md) — The type that provides the URL for an app intent.
- [`CustomURLRepresentationParameterConvertible`](customurlrepresentationparameterconvertible.md) — An interface that allows a type to express its contents in a URL representation.
