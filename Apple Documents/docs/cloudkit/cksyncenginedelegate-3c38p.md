---
title: "CKSyncEngineDelegate"
path: /documentation/cloudkit/cksyncenginedelegate-3c38p
url: https://developer.apple.com/documentation/cloudkit/cksyncenginedelegate-3c38p
kind: protocol
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineDelegate

*Protocol*

An interface for providing record data to a sync engine and customizing that engine’s behavior.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@protocol CKSyncEngineDelegate <NSObject>
```

## Overview

> **Important**
>
> [`CKSyncEngine`](cksyncengine-4b4w9.md) delivers events serially, which means the delegate doesn’t receive the next event until it finishes handling the current one. To maintain this ordering, don’t call sync engine methods from your delegate that may cause the engine to generate additional events. For example, don’t invoke [`fetchChangesWithCompletionHandler:`](cksyncengine-4b4w9/fetchchangeswithcompletionhandler_~014233.md) or [`sendChangesWithCompletionHandler:`](cksyncengine-4b4w9/sendchangeswithcompletionhandler_~6977cd.md) from within [`syncEngine:handleEvent:`](cksyncenginedelegate-3c38p/syncengine_handleevent_~98fb39.md).

## Topics

### Handling sync events

- [`syncEngine:handleEvent:`](cksyncenginedelegate-3c38p/syncengine_handleevent_~98fb39.md) — Tells the delegate to handle the specified sync event.
- [`CKSyncEngineEvent`](cksyncengineevent.md) — An event that occurs during a sync operation.

### Sending changes

- [`syncEngine:nextRecordZoneChangeBatchForContext:`](cksyncenginedelegate-3c38p/syncengine_nextrecordzonechangebatchforcontext_~419b29.md) — Asks the delegate to provide the next set of record changes to send to the server.
- [`CKSyncEngineSendChangesContext`](cksyncenginesendchangescontext.md) — The context of an attempt to send changes to the server.
- [`CKSyncEngineRecordZoneChangeBatch`](cksyncenginerecordzonechangebatch.md) — An object that contains the record changes for a single send operation.

### Instance Methods

- [`syncEngine:nextFetchChangesOptionsForContext:`](cksyncenginedelegate-3c38p/syncengine_nextfetchchangesoptionsforcontext_~16ff0d.md) — Returns a custom set of options for CKSyncEngine to use while fetching changes.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
