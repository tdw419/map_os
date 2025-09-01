# MapOS Unity AR Client

Unity AR Foundation template for MapOS spatial computing. Creates AR program/file tiles anchored to real-world GPS coordinates.

## Prerequisites

### Unity Setup
1. **Unity 2022.3 LTS** or newer
2. **Android Build Support** module installed
3. **XR Plug-in Management** package

### Required Packages (Install via Package Manager)
```
AR Foundation (com.unity.xr.arfoundation) - 5.0.7+
ARCore XR Plugin (com.unity.xr.arcore) - 5.0.7+  
ARCore Extensions (com.google.ar.core.arcore-extensions) - 1.41.0+
WebSocketSharp-netstandard (via Git URL or Asset Store)
```

### Android Configuration
- **Minimum API Level**: Android 7.0 (API level 24)
- **Target API Level**: Android 13 (API level 33)+
- **Required Permissions**: 
  - Camera
  - Fine Location
  - Internet

## Quick Start

1. **Create New 3D Project** in Unity
2. **Install Required Packages** (see above)
3. **Copy Scripts** from `/Scripts/` to `Assets/Scripts/`
4. **Set up Scene** following Scene Setup below
5. **Configure ARCore** in XR Plug-in Management
6. **Build & Deploy** to Android device

## Scene Setup

### 1. Create AR Session Origin
```
Hierarchy:
├── AR Session Origin
│   ├── AR Camera
│   ├── AR Session  
│   └── AR Earth Manager (ARCore Extensions component)
└── MapOS Manager (Empty GameObject)
    └── MapOSArManager script
```

### 2. Configure Components

**AR Session Origin**:
- Add `ARSessionOrigin` component

**AR Camera**:
- Remove regular Camera component
- Add `ARCamera` component
- Add `ARCameraManager` component  

**AR Earth Manager**:
- Add `AREarthManager` component
- Enable "Earth Tracking"

**MapOS Manager**:
- Add `MapOSArManager` script (see Scripts section)
- Set MapOS URL: `ws://YOUR_COMPUTER_IP:7878`

### 3. XR Plug-in Management Settings

**Project Settings > XR Plug-in Management**:
- Initialize XR on Startup: ✓
- Providers: ARCore ✓

**ARCore Settings**:
- Requirement: Required
- Depth: Optional  
- Camera Facing: World

## Scripts Usage

### MapOSArManager
Main AR manager that:
- Connects to MapOS WebSocket server
- Waits for GPS + ARCore localization
- Converts screen taps to ENU coordinates
- Creates program/file tiles via MapOS commands
- Renders AR quads for each tile

### Key Methods
```csharp
// Wait for Earth localization
await WaitForEarthLocalization();

// Send AR transform to MapOS  
SetupArTransform();

// Handle screen tap
HandleArTouch(Vector2 screenPos);

// Create program tile at ENU position
CreateProgramTile(Vector3 enuPos, string programPath);
```

## AR OS User Flow

1. **Launch app** on Android device
2. **Point camera around** until "Earth Tracking" = Tracking
3. **Tap screen** to create program tiles at that real-world location
4. **MapOS processes** command and returns tile ID
5. **Unity spawns** AR quad representing the program
6. **Tap existing tile** to select (sends ar_select command)

## Debugging

### Common Issues

**"Waiting for Earth localization"**:
- Check GPS permissions granted
- Move to area with good GPS signal  
- Point camera at textured surfaces
- Wait 10-30 seconds outdoors

**WebSocket connection failed**:
- Verify MapOS server running: `cd map_os_bevy && cargo run`
- Check firewall allows port 7878
- Use computer's IP address, not localhost
- Test with `ws://192.168.1.XXX:7878`

**No tiles appearing**:
- Check Unity Console for MapOS response logs
- Verify set_ar_transform sent successfully
- Check MapOS server logs for command processing

### Development Workflow

1. **Start MapOS server**: `RUST_LOG=info cargo run` 
2. **Build Unity APK** with Development Build enabled
3. **Install on device** via USB or wirelessly
4. **View logs** via `adb logcat -s Unity`
5. **Iterate** on tile positioning and interaction

## Network Configuration

### Local Development
```csharp
public string mapOsUrl = "ws://192.168.1.100:7878"; // Your computer's IP
```

### Production Deployment  
```csharp
public string mapOsUrl = "ws://your-server.com:7878"; // Cloud server
```

## Advanced Features

### Google 3D Tiles Integration
Add Cesium for Unity package for photorealistic world rendering:
```
com.cesium.unity (via Package Manager)
```

Configure with Google Maps Platform API key.

### Custom Tile Rendering
Override `SpawnTileVisual()` to create custom 3D models, UI panels, or interactive elements for different tile types.

### Multi-user Synchronization
Multiple devices can connect to same MapOS server. Tiles created by one user appear for others in real-time.

## Performance Tips

- Limit active tile count (cull distant tiles)
- Use simple quad meshes for tiles initially  
- Batch WebSocket messages when possible
- Cache tile visuals off-screen rather than destroying
- Test on target hardware early and often

## Next Steps

1. **Get basic loop working**: tap → tile → quad
2. **Add tile interaction**: selection, movement, deletion
3. **Implement file/program launching** 
4. **Add 3D Tiles** for world context
5. **Multi-user testing** with multiple devices