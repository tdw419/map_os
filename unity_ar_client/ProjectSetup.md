# MapOS Unity AR Project Setup Guide

Complete step-by-step setup for MapOS AR client development.

## 1. Unity Project Creation

### New Project Setup
1. Open **Unity Hub**
2. Click **New Project** 
3. Select **3D (Built-in Render Pipeline)** template
4. Name: `MapOS_AR_Client`
5. Location: Choose appropriate directory
6. Click **Create Project**

### Platform Configuration  
1. **File > Build Settings**
2. Select **Android** platform
3. Click **Switch Platform**
4. **Player Settings**:
   - Company Name: Your organization
   - Product Name: MapOS AR
   - Package Name: `com.yourcompany.mapos.ar`
   - Minimum API Level: Android 7.0 (API 24)
   - Target API Level: Android 13 (API 33)
   - Scripting Backend: IL2CPP
   - Target Architectures: ARM64

## 2. Package Installation

### Via Package Manager (Window > Package Manager)

**Unity Registry Packages:**
```
AR Foundation (com.unity.xr.arfoundation) - 5.0.7+
ARCore XR Plugin (com.unity.xr.arcore) - 5.0.7+
TextMeshPro (com.unity.textmeshpro) - 3.0.6+
```

**Git URL Packages:**
1. Click **+** button > **Add package from git URL**
2. Add: `https://github.com/google-ar/arcore-unity-extensions.git`
3. This installs ARCore Extensions

**Third-Party Packages:**
- **Newtonsoft JSON**: Window > Package Manager > Unity Registry > Search "JSON" > Install
- **WebSocketSharp**: Download from Unity Asset Store or GitHub

### Manual WebSocketSharp Installation (if needed)
1. Download `websocket-sharp.dll` from NuGet or GitHub
2. Create `Assets/Plugins/` folder
3. Copy DLL to `Assets/Plugins/websocket-sharp.dll`
4. Select DLL in Project window
5. Inspector: Check **Any Platform**, Apply

## 3. XR Configuration

### XR Plug-in Management
1. **Edit > Project Settings**
2. **XR Plug-in Management**
3. ✓ **Initialize XR on Startup**
4. Android tab: ✓ **ARCore** 

### ARCore Provider Settings
1. Still in Project Settings
2. **XR Plug-in Management > ARCore**
3. Requirement: **Required**
4. Depth: **Optional** (or Required if needed)
5. Camera Facing Direction: **World**

## 4. Android Configuration

### Permissions (Edit > Project Settings > XR Plug-in Management > ARCore)
ARCore Extensions will handle most permissions, but verify:
- ✓ Camera
- ✓ Fine Location  
- ✓ Internet

### Gradle Settings
If build issues occur:
1. **File > Build Settings > Player Settings**
2. **Publishing Settings > Build**
3. Custom Main Gradle Template: ✓
4. Custom Gradle Properties Template: ✓

## 5. Scene Setup

### Create AR Scene
1. **File > New Scene**
2. Save as `MapOS_AR_Scene`

### Hierarchy Setup
```
Scene Root
├── Directional Light (default)
├── AR Session Origin
│   ├── AR Camera  
│   └── AR Session
├── AR Earth Manager (Empty GameObject)
└── MapOS Manager (Empty GameObject)
```

### Component Configuration

**AR Session Origin:**
- Add Component: `AR Session Origin`
- AR Camera: Child object with `AR Camera` component
- AR Session: Child object with `AR Session` component

**AR Camera:**
- Remove default `Camera` component
- Add `AR Camera` component
- Add `AR Camera Manager` component

**AR Earth Manager:**
- Add Component: `AR Earth Manager` (from ARCore Extensions)
- Earth Tracking: ✓ **Enabled**

**MapOS Manager:**
- Add Component: `MapOS AR Manager` (your script)
- Configure MapOS URL: `ws://YOUR_COMPUTER_IP:7878`
- Assign AR Camera reference
- Assign Earth Manager reference

## 6. Script Integration

### Copy Scripts
1. Create `Assets/Scripts/MapOS/` folder
2. Copy provided scripts:
   - `MapOSArManager.cs`
   - `MapOSDebugUI.cs` (optional)

### Script References
In MapOS Manager GameObject:
- **AR Camera**: Drag AR Camera from hierarchy
- **Earth Manager**: Drag AR Earth Manager from hierarchy
- **MapOS URL**: Set to your computer's IP (e.g., `ws://192.168.1.100:7878`)

## 7. Material Setup (Optional)

### Tile Material
1. **Assets > Create > Material**
2. Name: `TileMaterial`
3. Set color/texture as desired
4. Assign to MapOS AR Manager component

## 8. Build Configuration

### Build Settings
1. **File > Build Settings**
2. **Add Open Scenes** (add your AR scene)
3. Platform: Android
4. **Player Settings**:
   - Configuration: Release (for device testing)
   - Scripting Backend: IL2CPP
   - API Compatibility: .NET Standard 2.1
   - Target Architectures: ARM64

### Development Build (Recommended)
- ✓ **Development Build**
- ✓ **Script Debugging** (optional)
- This enables console logs and easier debugging

## 9. Device Testing

### Prerequisites
- Android device with ARCore support
- USB Debugging enabled
- Computer and device on same network (for MapOS connection)

### First Build
1. Connect device via USB
2. **File > Build and Run**
3. Choose APK location
4. Wait for build and install

### Network Configuration
- Start MapOS server: `cd map_os_bevy && RUST_LOG=info cargo run`
- Note your computer's IP address
- Update MapOS URL in Unity script if needed
- Ensure firewall allows port 7878

## 10. Troubleshooting

### Common Build Errors

**"No active UnityEngine.XR.XRDisplaySubsystem"**
- Ensure XR Plug-in Management is configured
- ARCore provider is checked for Android
- Initialize XR on Startup is enabled

**ARCore Extensions errors**
- Check Google Play Services AR is installed on device
- Verify ARCore Extensions package version compatibility
- Try Project Settings > XR > ARCore > Requirement: Optional (for testing)

**WebSocket connection fails**
- Check MapOS server is running
- Verify IP address and port
- Test with `telnet YOUR_IP 7878`
- Check firewall settings

### Runtime Issues

**"Waiting for Earth localization" forever**
- Ensure device has GPS signal (go outdoors)
- Point camera at textured surfaces
- Move device slowly to build visual-inertial tracking
- Check location permissions are granted

**No tiles appearing**  
- Check Unity Console for errors
- Verify WebSocket connection in logs
- Test with MapOS server logs: `RUST_LOG=info cargo run`
- Ensure set_ar_transform command succeeded

### Performance Tips
- Test on target hardware early
- Use Development Build for debugging
- Monitor frame rate and thermal throttling
- Optimize tile rendering for your use case

## 11. Next Steps

Once basic setup works:
1. **Verify AR tracking** and WebSocket connection
2. **Test tile creation** by tapping screen
3. **Add custom tile visuals** and interactions
4. **Integrate Google 3D Tiles** for world context
5. **Implement multi-user** scenarios

## 12. Advanced Configuration

### Google 3D Tiles (Optional)
1. Install Cesium for Unity package
2. Get Google Maps Platform API key
3. Configure photorealistic 3D tiles
4. Align with AR coordinate system

### Production Deployment
- Use Release build configuration
- Remove debug UI and logging
- Configure proper app signing
- Test on multiple device models
- Consider cloud hosting for MapOS server