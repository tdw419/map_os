using UnityEngine;
using UnityEngine.XR.ARFoundation;
using UnityEngine.XR.ARCore;
using Google.XR.ARCoreExtensions;
using WebSocketSharp;
using System;
using System.Collections;
using System.Collections.Generic;
using Newtonsoft.Json;

namespace MapOS.AR
{
    public class MapOSArManager : MonoBehaviour
    {
        [Header("AR Components")]
        public AREarthManager earthManager;
        public ARCameraManager cameraManager;
        public Camera arCamera;
        
        [Header("MapOS Connection")]
        public string mapOsUrl = "ws://127.0.0.1:7878";
        public float reconnectDelay = 3f;
        public float pingInterval = 1f; // Optional: ping for redundant event flushing
        public bool enablePingKeepAlive = false; // Server now flushes proactively
        
        [Header("Tile Rendering")]
        public Material tileMaterial;
        public float tileSize = 0.2f;
        
        [Header("Debug")]
        public bool enableDebugLogs = true;
        
        [Header("Events")]
        public System.Action<TileSelectionEvent> OnTileSelectedRemotely;
        public System.Action<ArFocusEvent> OnArFocusChanged;
        public System.Action OnMapOSConnected;
        public System.Action OnMapOSDisconnected;
        
        private WebSocket ws;
        private ArTransform currentTransform;
        private bool isLocalized = false;
        private bool isConnected = false;
        
        // Tile management
        private Dictionary<ulong, GameObject> activeTiles = new Dictionary<ulong, GameObject>();
        private ulong nextTileId = 1;
        
        // Touch handling
        private Camera mainCamera;
        private bool isTouchEnabled = false;
        
        // Ping system for event delivery
        private Coroutine pingCoroutine;
        
        void Start()
        {
            mainCamera = arCamera ?? Camera.main;
            StartCoroutine(InitializeArOS());
        }
        
        void Update()
        {
            if (isTouchEnabled && isLocalized && Input.touchCount > 0)
            {
                var touch = Input.GetTouch(0);
                if (touch.phase == TouchPhase.Ended)
                {
                    HandleArTouch(touch.position);
                }
            }
            
            // Debug keyboard input for testing
            if (Application.isEditor && Input.GetMouseButtonUp(0))
            {
                HandleArTouch(Input.mousePosition);
            }
        }
        
        IEnumerator InitializeArOS()
        {
            DebugLog("Starting MapOS AR initialization...");
            
            // Connect to MapOS
            yield return StartCoroutine(ConnectToMapOS());
            
            // Wait for Earth localization
            yield return StartCoroutine(WaitForEarthLocalization());
            
            // Set up AR transform
            SetupArTransform();
            
            // Subscribe to events
            SubscribeToEvents();
            
            // Enable interaction
            isTouchEnabled = true;
            DebugLog("MapOS AR OS ready for interaction!");
        }
        
        IEnumerator ConnectToMapOS()
        {
            while (!isConnected)
            {
                try
                {
                    DebugLog($"Connecting to MapOS at {mapOsUrl}...");
                    
                    ws = new WebSocket(mapOsUrl);
                    ws.OnOpen += OnWebSocketOpen;
                    ws.OnMessage += OnMapOsMessage;
                    ws.OnError += OnWebSocketError;
                    ws.OnClose += OnWebSocketClose;
                    
                    ws.Connect();
                    
                    // Wait for connection
                    float timeout = 5f;
                    while (!isConnected && timeout > 0)
                    {
                        timeout -= Time.deltaTime;
                        yield return null;
                    }
                    
                    if (!isConnected)
                    {
                        DebugLog($"Connection timeout. Retrying in {reconnectDelay}s...");
                        yield return new WaitForSeconds(reconnectDelay);
                    }
                }
                catch (Exception e)
                {
                    DebugLog($"Connection failed: {e.Message}. Retrying in {reconnectDelay}s...");
                    yield return new WaitForSeconds(reconnectDelay);
                }
            }
        }
        
        IEnumerator WaitForEarthLocalization()
        {
            DebugLog("Waiting for Earth localization...");
            DebugLog("Point your camera at textured surfaces and move around slowly.");
            
            while (earthManager.earthTrackingState != TrackingState.Tracking)
            {
                string status = GetLocalizationStatus();
                DebugLog($"Localization status: {status}");
                yield return new WaitForSeconds(1f);
            }
            
            // Wait extra time for accuracy to improve
            yield return new WaitForSeconds(2f);
            
            isLocalized = true;
            DebugLog("Earth localized successfully!");
        }
        
        string GetLocalizationStatus()
        {
            var earthState = earthManager.earthTrackingState;
            var pose = earthManager.cameraGeospatialPose;
            
            return $"Earth: {earthState}, " +
                   $"GPS Accuracy: {pose.horizontalAccuracy:F1}m, " +
                   $"Heading: {pose.headingAccuracy:F1}°";
        }
        
        void SetupArTransform()
        {
            var pose = earthManager.cameraGeospatialPose;
            var cameraTransform = mainCamera.transform;
            
            // Create AR transform
            currentTransform = new ArTransform
            {
                version = 1,
                anchor_id = System.Guid.NewGuid().ToString(),
                enu_origin = new Vector3(0, 0, 0), // ENU origin at current position
                map_origin_xy = new Vector2(0, 0), // Map origin  
                yaw_deg = pose.heading, // Use GPS heading
                scale_map_per_meter = 10f, // 10 map units per meter
                updated_at = System.DateTime.UtcNow.ToString("o")
            };
            
            // Send to MapOS
            var cmd = new MapOSCommand
            {
                command = "set_ar_transform",
                transform = currentTransform
            };
            
            SendCommand(cmd);
            DebugLog($"Sent AR Transform - GPS: ({pose.latitude:F6}, {pose.longitude:F6}), Heading: {pose.heading:F1}°");
        }
        
        void SubscribeToEvents()
        {
            var subscribeCmd = new MapOSCommand
            {
                command = "subscribe_events",
                types = new string[] { "selected", "focused" }
            };
            
            SendCommand(subscribeCmd);
            DebugLog("Subscribed to MapOS events: selected, focused");
        }
        
        void Update()
        {
            if (isTouchEnabled && isLocalized && Input.touchCount > 0)
            {
                var touch = Input.GetTouch(0);
                if (touch.phase == TouchPhase.Ended)
                {
                    HandleArTouch(touch.position);
                }
            }
            
            // Debug keyboard input for testing
            if (Application.isEditor && Input.GetMouseButtonUp(0))
            {
                HandleArTouch(Input.mousePosition);
            }
        }
        
        void HandleArTouch(Vector2 screenPos)
        {
            // Raycast from camera to find ground intersection
            var ray = mainCamera.ScreenPointToRay(screenPos);
            
            // Check if we hit an existing tile first
            if (Physics.Raycast(ray, out RaycastHit hit, Mathf.Infinity))
            {
                var tileObject = hit.collider.gameObject;
                if (tileObject.name.StartsWith("Tile_"))
                {
                    // Parse tile ID and select it
                    if (ulong.TryParse(tileObject.name.Substring(5), out ulong tileId))
                    {
                        SelectTile(tileId);
                        return;
                    }
                }
            }
            
            // No tile hit - create new tile at ground plane intersection
            if (IntersectGroundPlane(ray, out Vector3 worldPoint))
            {
                // Convert Unity world to ENU coordinates
                // In Unity AR: East=+X, North=+Z, Up=+Y
                var enuPos = new Vector3(worldPoint.x, worldPoint.z, worldPoint.y);
                
                CreateProgramTile(enuPos, GetRandomProgram());
            }
        }
        
        bool IntersectGroundPlane(Ray ray, out Vector3 intersection)
        {
            // Intersect with horizontal plane at camera height - 1.5m (assumed ground level)
            float groundY = mainCamera.transform.position.y - 1.5f;
            float t = (groundY - ray.origin.y) / ray.direction.y;
            
            if (t > 0)
            {
                intersection = ray.origin + ray.direction * t;
                return true;
            }
            
            intersection = Vector3.zero;
            return false;
        }
        
        void CreateProgramTile(Vector3 enuPos, string programPath)
        {
            var cmd = new MapOSCommand
            {
                command = "create_program_tile",
                path = programPath,
                label = $"AR {System.IO.Path.GetFileNameWithoutExtension(programPath)}",
                drop = "at", // Create at specified position
                // Note: We're not using space/position for now, letting the server use x/y
                x = enuPos.x,
                y = enuPos.y
            };
            
            SendCommand(cmd);
            DebugLog($"Created program tile: {programPath} at ENU {enuPos}");
        }
        
        void SelectTile(ulong tileId)
        {
            var cmd = new MapOSCommand
            {
                command = "ar_select",
                id = tileId
            };
            
            SendCommand(cmd);
            DebugLog($"Selected tile: {tileId}");
            
            // Visual feedback
            if (activeTiles.ContainsKey(tileId))
            {
                StartCoroutine(HighlightTile(activeTiles[tileId]));
            }
        }
        
        IEnumerator HighlightTile(GameObject tile)
        {
            var renderer = tile.GetComponent<Renderer>();
            var originalColor = renderer.material.color;
            
            // Flash yellow
            renderer.material.color = Color.yellow;
            yield return new WaitForSeconds(0.2f);
            renderer.material.color = originalColor;
        }
        
        string GetRandomProgram()
        {
            string[] programs = {
                "notepad.exe",
                "calc.exe", 
                "mspaint.exe",
                "cmd.exe",
                "explorer.exe",
                "chrome.exe"
            };
            return programs[UnityEngine.Random.Range(0, programs.Length)];
        }
        
        void SendCommand(object command)
        {
            if (ws != null && ws.ReadyState == WebSocketState.Open)
            {
                string json = JsonConvert.SerializeObject(command);
                ws.Send(json);
                DebugLog($"Sent: {json}");
            }
            else
            {
                DebugLog("Cannot send command - WebSocket not connected");
            }
        }
        
        // WebSocket Event Handlers
        void OnWebSocketOpen(object sender, EventArgs e)
        {
            isConnected = true;
            DebugLog("Connected to MapOS server");
            
            // Start optional ping coroutine (server now flushes proactively)
            if (enablePingKeepAlive)
            {
                if (pingCoroutine != null) StopCoroutine(pingCoroutine);
                pingCoroutine = StartCoroutine(PingLoop());
            }
            
            OnMapOSConnected?.Invoke();
        }
        
        void OnMapOsMessage(object sender, MessageEventArgs e)
        {
            DebugLog($"MapOS Response: {e.Data}");
            
            try
            {
                var response = JsonConvert.DeserializeObject<MapOSResponse>(e.Data);
                
                if (response.ok && response.id.HasValue)
                {
                    // Successful command with ID - spawn tile visual
                    SpawnTileVisual(response.id.Value);
                }
                else if (!string.IsNullOrEmpty(response.error))
                {
                    DebugLog($"MapOS Error: {response.error}");
                }
                
                // Handle events
                if (!string.IsNullOrEmpty(response.@event))
                {
                    HandleMapOSEvent(response);
                }
            }
            catch (Exception ex)
            {
                DebugLog($"Failed to parse MapOS response: {ex.Message}");
            }
        }
        
        void HandleMapOSEvent(MapOSResponse response)
        {
            switch (response.@event)
            {
                case "selected":
                    HandleTileSelected(response);
                    break;
                    
                case "focused":
                    HandleArFocused(response);
                    break;
                    
                default:
                    DebugLog($"Unknown event: {response.@event}");
                    break;
            }
        }
        
        void HandleTileSelected(MapOSResponse response)
        {
            if (!response.id.HasValue) return;
            
            ulong tileId = response.id.Value;
            DebugLog($"Tile selected remotely: {tileId}");
            
            // Highlight the selected tile
            if (activeTiles.ContainsKey(tileId))
            {
                StartCoroutine(HighlightTile(activeTiles[tileId]));
            }
            
            // Could also show context menu, play sound, etc.
            OnTileSelectedRemotely?.Invoke(tileId);
        }
        
        void HandleArFocused(MapOSResponse response)
        {
            if (response.position.HasValue)
            {
                var focusEvent = new ArFocusEvent
                {
                    position = response.position,
                    radius_meters = response.radius_meters,
                    radius_map = response.radius_map,
                    version = response.version
                };

                DebugLog($"AR Focus event received at ({focusEvent.position.Value.x:F1}, {focusEvent.position.Value.y:F1}) with radius {focusEvent.radius_meters}m");

                // Could update chunk prioritization visualization,
                // show focus area indicator, etc.
                OnArFocusChanged?.Invoke(focusEvent);

                // Visual feedback - show focus circle
                ShowFocusIndicator(response.position.Value);
            }
        }
        
        void ShowFocusIndicator(Vector2 focusPosition)
        {
            // Create a temporary visual indicator at the focus position
            DebugLog($"Showing focus indicator at map position ({focusPosition.x:F1}, {focusPosition.y:F1})");
            
            // In a full implementation, you could:
            // - Show a circle or highlight on the ground
            // - Update chunk loading priorities
            // - Show UI indication of focused area
        }
        
        void OnWebSocketError(object sender, ErrorEventArgs e)
        {
            DebugLog($"MapOS WebSocket Error: {e.Message}");
            isConnected = false;
        }
        
        void OnWebSocketClose(object sender, CloseEventArgs e)
        {
            DebugLog($"MapOS WebSocket Closed: {e.Reason}");
            isConnected = false;
            
            // Stop ping coroutine
            if (pingCoroutine != null) 
            {
                StopCoroutine(pingCoroutine);
                pingCoroutine = null;
            }
            
            OnMapOSDisconnected?.Invoke();
            
            // Auto-reconnect
            if (gameObject.activeInHierarchy)
            {
                StartCoroutine(ReconnectAfterDelay());
            }
        }
        
        IEnumerator ReconnectAfterDelay()
        {
            yield return new WaitForSeconds(reconnectDelay);
            if (!isConnected)
            {
                yield return StartCoroutine(ConnectToMapOS());
                
                // Re-send transform if reconnected
                if (isConnected && currentTransform != null)
                {
                    SetupArTransform();
                }
            }
        }
        
        void SpawnTileVisual(ulong tileId)
        {
            // Create AR quad to represent the tile
            var quad = GameObject.CreatePrimitive(PrimitiveType.Quad);
            quad.name = $"Tile_{tileId}";
            quad.transform.localScale = Vector3.one * tileSize;
            
            // Apply material if provided
            if (tileMaterial != null)
            {
                quad.GetComponent<Renderer>().material = tileMaterial;
            }
            
            // Add collider for interaction
            var collider = quad.GetComponent<Collider>();
            if (collider == null)
            {
                quad.AddComponent<BoxCollider>();
            }
            
            // Position will be updated when we get tile position from server
            // For now, position in front of camera as placeholder
            var cameraTransform = mainCamera.transform;
            quad.transform.position = cameraTransform.position + cameraTransform.forward * 2f;
            quad.transform.LookAt(cameraTransform);
            
            // Store reference
            activeTiles[tileId] = quad;
            
            DebugLog($"Spawned visual for tile {tileId}");
        }
        
        IEnumerator PingLoop()
        {
            while (isConnected)
            {
                yield return new WaitForSeconds(pingInterval);
                
                if (isConnected)
                {
                    var pingCmd = new MapOSCommand
                    {
                        command = "ping"
                    };
                    SendCommand(pingCmd);
                }
            }
        }
        
        void DebugLog(string message)
        {
            if (enableDebugLogs)
            {
                Debug.Log($"[MapOS AR] {message}");
            }
        }
        
        void OnDestroy()
        {
            if (pingCoroutine != null)
            {
                StopCoroutine(pingCoroutine);
            }
            
            if (ws != null)
            {
                ws.Close();
            }
        }
    }
    
    // Data structures for MapOS communication

    public class TileSelectionEvent
    {
        public ulong id;
        public string type;
        public Vector2? position;
    }

    public class ArFocusEvent
    {
        public Vector2? position;
        public float? radius_meters;
        public float? radius_map;
        public string version;
    }
    
    [System.Serializable]
    public class ArTransform
    {
        public uint version;
        public string anchor_id;
        public Vector3 enu_origin;
        public Vector2 map_origin_xy;
        public float yaw_deg;
        public float scale_map_per_meter;
        public string updated_at;
    }
    
    [System.Serializable]
    public class MapOSCommand
    {
        public string command;
        public ArTransform transform;
        public string path;
        public string label;
        public string drop;
        public float? x;
        public float? y;
        public ulong? id;
        public string[] types;      // For subscribe_events
        public string[] eventTypes; // Alternative field name
    }
    
    [System.Serializable]
    public class MapOSResponse
    {
        public bool ok;
        public ulong? id;
        public string error;
        public string @event;
        public string message;
        public Vector2? position;
        public string type;
        public float? radius_meters;
        public float? radius_map;
        public string version;
        public object data; // For additional event data
    }
}