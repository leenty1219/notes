---
title: "Accessory control"
path: /documentation/matter/accessory-control
url: https://developer.apple.com/documentation/matter/accessory-control
kind: collectionGroup
module: Matter
---

# Accessory control

*API Collection*

Communicate with commissioned Matter accessories.

## Overview

Once you’ve commissioned a Matter accessory, use these methods to read and write data, subscribe to data updates, and send commands.

## Topics

### Controlling accessories

- [`MTRAttributeRequestPath`](mtrattributerequestpath.md)
- [`MTREventRequestPath`](mtreventrequestpath.md)
- [`MTRProductIdentity`](mtrproductidentity.md)
- [`MTRDevice`](mtrdevice.md)
- [`MTRBaseDevice`](mtrbasedevice.md)
- [`MTRClusterStateCacheContainer`](mtrclusterstatecachecontainer.md)
- [`MTRWriteParams`](mtrwriteparams.md)
- [`MTRReadParams`](mtrreadparams.md)
- [`MTRSubscribeParams`](mtrsubscribeparams.md)
- [`MTRClusterPath`](mtrclusterpath.md)
- [`MTRAttributePath`](mtrattributepath.md)
- [`MTREventPath`](mtreventpath.md)
- [`MTRCommandPath`](mtrcommandpath.md)
- [`MTRAttributeReport`](mtrattributereport.md)
- [`MTREventReport`](mtreventreport.md)
- [`MTRDeviceDelegate`](mtrdevicedelegate.md)
- [`MTRDeviceControllerClientProtocol`](mtrdevicecontrollerclientprotocol.md)
- [`MTRDeviceControllerServerProtocol`](mtrdevicecontrollerserverprotocol.md)
- [`MTRAsyncCallbackQueueWorkItem`](mtrasynccallbackqueueworkitem.md) *(deprecated)*
- [`MTRAsyncCallbackWorkQueue`](mtrasynccallbackworkqueue.md) *(deprecated)*
- [`MTRAttributeCacheContainer`](mtrattributecachecontainer.md) *(deprecated)*
- [`MTROTAHeaderParser`](mtrotaheaderparser.md) *(deprecated)*

### Logging information

- [`MTRLogCallback`](mtrlogcallback.md)
- [`MTRSetLogCallback(_:_:)`](mtrsetlogcallback(____)~035c0d.md)

### Handling errors

- [`MTRDeviceErrorHandler`](mtrdeviceerrorhandler.md)
- [`MTRError`](mtrerror.md)
- [`MTRError.Code`](mtrerror/code.md)
