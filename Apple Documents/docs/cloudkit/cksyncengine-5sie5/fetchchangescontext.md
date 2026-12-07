---
title: "CKSyncEngine.FetchChangesContext"
path: /documentation/cloudkit/cksyncengine-5sie5/fetchchangescontext
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/fetchchangescontext
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.FetchChangesContext

*Structure*

The context of an attempt to fetch changes from the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct FetchChangesContext
```

## Overview

The sync engine might attempt to fetch changes from the server for many reasons. For example, if you call [`fetchChanges(_:)`](fetchchanges(__)~bc46f3.md), it tries to fetch changes immediately. Or if it receives a push notification, it schedules an automatic sync and fetch changes when the scheduler task runs.

## Topics

### Instance Properties

- [`options`](fetchchangescontext/options.md) — The options being used for this attempt to fetch changes.
- [`reason`](fetchchangescontext/reason.md) — The reason why the sync engine is attempting to fetch changes.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
