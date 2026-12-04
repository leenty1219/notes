---
title: "Audio routing"
path: /documentation/avfaudio/audio-routing
url: https://developer.apple.com/documentation/avfaudio/audio-routing
kind: collectionGroup
module: AVFAudio
---

# Audio routing

*API Collection*

Inspect and configure audio routes, ports, and data sources.

## Topics

### Inspecting the current route

- [`currentRoute`](avaudiosession/currentroute.md) — A description of the current audio route’s input and output ports.
- [`AVAudioSessionRouteDescription`](avaudiosessionroutedescription.md) — An object that describes the input and output ports associated with a session’s audio route.
- [`AVAudioSessionPortDescription`](avaudiosessionportdescription.md) — Information about the capabilities of the port and the hardware channels it supports.
- [`routeChangeNotification`](avaudiosession/routechangenotification.md) — A notification the system posts when its audio route changes.

### Configuring inputs

- [`isInputAvailable`](avaudiosession/isinputavailable.md) — A Boolean value that indicates whether an audio input path is available.
- [`availableInputs`](avaudiosession/availableinputs.md) — An array of input ports available for audio routing.
- [`preferredInput`](avaudiosession/preferredinput.md) — The preferred input port for audio routing.
- [`setPreferredInput(_:)`](avaudiosession/setpreferredinput(__)~d174e0.md) — Sets the preferred input port for audio routing.
- [`inputDataSource`](avaudiosession/inputdatasource.md) — The currently selected input data source.
- [`inputDataSources`](avaudiosession/inputdatasources.md) — An array of available data sources for the audio session’s current input port.
- [`setInputDataSource(_:)`](avaudiosession/setinputdatasource(__)~2ad368.md) — Selects a data source for the audio session’s current input port.
- [`availableInputsChangeNotification`](avaudiosession/availableinputschangenotification.md)

### Configuring outputs

- [`outputDataSources`](avaudiosession/outputdatasources.md) — An array of available output data sources for the current audio route.
- [`outputDataSource`](avaudiosession/outputdatasource.md) — The currently selected output data source.
- [`setOutputDataSource(_:)`](avaudiosession/setoutputdatasource(__)~368ad9.md) — Sets the output data source for an audio session.
- [`AVAudioSessionDataSourceDescription`](avaudiosessiondatasourcedescription.md) — An object that defines a data source for an audio input or output, giving information such as the source’s name, location, and orientation.
- [`overrideOutputAudioPort(_:)`](avaudiosession/overrideoutputaudioport(__)~b7e163.md) — Temporarily changes the current audio route.
