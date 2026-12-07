---
title: "StartDiveIntent"
path: /documentation/appintents/startdiveintent
url: https://developer.apple.com/documentation/appintents/startdiveintent
kind: protocol
module: App Intents
platforms: "watchOS 9.0+"
---

# StartDiveIntent

*Protocol*

An App Intent that lets people start a dive session when they press the Action button on Apple Watch Ultra.

**Availability:** watchOS 9.0+

```swift
protocol StartDiveIntent : SystemIntent
```

## Mentioned in

- [Responding to the Action button on Apple Watch Ultra](actionbuttonarticle.md)

## Overview

To implement the start dive action, create a structure that adopts the `StartDiveIntent` protocol.

```swift
struct MyStartDiveIntent: StartDiveIntent {

    static var title: LocalizedStringResource = "Starting a dive session."

    func perform() async throws -> some IntentResult {
        logger.debug("*** Starting a dive session. ***")

        await DiveManager.shared.start()
        return .result(actionButtonIntent: StartDive())
    }
}
```

This intent needs a [`title`](appintent/title.md) property that provides a localized description of the action, and a [`perform()`](appintent/perform().md) method, which the system calls when it triggers the intent.

To read live depth, water pressure, and water temperature data, see [Accessing submersion data](../coremotion/accessing-submersion-data.md).

> **Important**
>
> Before you can access live dive data, your app needs to include an entitlement to access submersion data. For more information, see [Express interest in the Submerged Depth and Pressure API](https://developer.apple.com/contact/request/submerged-depth-pressure-api/).

For more information, see [Responding to the Action button on Apple Watch Ultra](actionbuttonarticle.md).

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.
