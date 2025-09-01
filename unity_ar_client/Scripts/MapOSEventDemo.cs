using UnityEngine;
using UnityEngine.UI;
using MapOS.AR;

namespace MapOS.AR
{
    /// <summary>
    /// Demo script showing how to subscribe to MapOS AR events
    /// Attach this to a GameObject in your scene to handle events
    /// </summary>
    public class MapOSEventDemo : MonoBehaviour
    {
        [Header("UI References")]
        public Text statusText;
        public Text eventLogText;
        public Button clearLogButton;
        
        [Header("Audio")]
        public AudioSource audioSource;
        public AudioClip tileSelectedSound;
        public AudioClip connectionSound;
        
        private MapOSArManager arManager;
        private string eventLog = "";
        
        void Start()
        {
            // Find the MapOS AR Manager
            arManager = FindObjectOfType<MapOSArManager>();
            
            if (arManager == null)
            {
                Debug.LogError("MapOSEventDemo: No MapOSArManager found in scene!");
                return;
            }
            
            // Subscribe to MapOS events
            arManager.OnMapOSConnected += HandleMapOSConnected;
            arManager.OnMapOSDisconnected += HandleMapOSDisconnected;
            arManager.OnTileSelectedRemotely += HandleTileSelected;
            arManager.OnArFocusChanged += HandleArFocusChanged;
            
            // Setup UI
            if (clearLogButton != null)
                clearLogButton.onClick.AddListener(ClearEventLog);
                
            UpdateStatusUI("Initializing...");
        }
        
        void HandleMapOSConnected()
        {
            Debug.Log("[Event Demo] MapOS Connected!");
            UpdateStatusUI("Connected to MapOS");
            LogEvent("✅ Connected to MapOS server");
            
            if (audioSource && connectionSound)
                audioSource.PlayOneShot(connectionSound);
        }
        
        void HandleMapOSDisconnected()
        {
            Debug.Log("[Event Demo] MapOS Disconnected!");
            UpdateStatusUI("Disconnected from MapOS");
            LogEvent("❌ Disconnected from MapOS server");
        }
        
        void HandleTileSelectedRemotely(TileSelectionEvent evt)
        {
            Debug.Log($"[Event Demo] Tile selected remotely: {evt.id} ({evt.type})");
            LogEvent($"🎯 Tile {evt.id} ({evt.type}) selected at {evt.position.Value.x:F1},{evt.position.Value.y:F1}");

            if (audioSource && tileSelectedSound)
                audioSource.PlayOneShot(tileSelectedSound);

            // Could trigger additional UI/visual effects here
            ShowTileSelectedEffect(evt.id);
        }
        
        void HandleArFocusChanged(ArFocusEvent evt)
        {
            if (evt.position.HasValue)
            {
                Debug.Log($"[Event Demo] AR Focus changed to: {evt.position.Value}");
                LogEvent($"🎯 Focus moved to ({evt.position.Value.x:F1}, {evt.position.Value.y:F1}) r:{evt.radius_meters}m v:{evt.version}");

                // Could show focus indicator, update chunk loading priorities, etc.
                ShowFocusIndicator(evt.position.Value);
            }
        }
        
        void ShowTileSelectedEffect(ulong tileId)
        {
            // Example: Flash screen border, show popup, etc.
            Debug.Log($"[Event Demo] Showing selection effect for tile {tileId}");
            
            // You could implement:
            // - Screen flash effect
            // - Popup with tile details
            // - Sound effects
            // - Haptic feedback
            // - Context menu
        }
        
        void ShowFocusIndicator(Vector2 focusPosition)
        {
            // Example: Show focus area on minimap, update chunk priorities
            Debug.Log($"[Event Demo] Showing focus indicator at {focusPosition}");
            
            // You could implement:
            // - Minimap focus circle
            // - Chunk loading visualization
            // - Performance optimizations based on focus
        }
        
        void UpdateStatusUI(string status)
        {
            if (statusText != null)
            {
                statusText.text = $"Status: {status}";
            }
        }
        
        void LogEvent(string eventMessage)
        {
            string timestamp = System.DateTime.Now.ToString("HH:mm:ss");
            eventLog += $"[{timestamp}] {eventMessage}\n";
            
            // Keep only last 10 events
            string[] lines = eventLog.Split('\n');
            if (lines.Length > 10)
            {
                eventLog = string.Join("\n", lines, lines.Length - 10, 10);
            }
            
            if (eventLogText != null)
            {
                eventLogText.text = eventLog;
            }
        }
        
        void ClearEventLog()
        {
            eventLog = "";
            if (eventLogText != null)
            {
                eventLogText.text = "";
            }
        }
        
        // Public methods you can call from buttons or other scripts
        public void SendTestFocus()
        {
            if (arManager != null)
            {
                // Send a test focus command
                var camera = Camera.main;
                Vector3 forward = camera.transform.position + camera.transform.forward * 5f;
                Vector3 enuPos = new Vector3(forward.x, forward.z, 0); // Convert to ENU
                
                Debug.Log($"[Event Demo] Sending test focus to {enuPos}");
                // This would require exposing a method in MapOSArManager
                // arManager.SendArFocus(enuPos, 25f);
            }
        }
        
        public void SendTestSelection()
        {
            // Send ar_select for the first tile we have
            if (arManager != null)
            {
                // This would require exposing activeTiles or a SelectTile method
                Debug.Log("[Event Demo] Would send test selection if implemented");
            }
        }
        
        void OnDestroy()
        {
            // Unsubscribe from events
            if (arManager != null)
            {
                arManager.OnMapOSConnected -= HandleMapOSConnected;
                arManager.OnMapOSDisconnected -= HandleMapOSDisconnected;
                arManager.OnTileSelectedRemotely -= HandleTileSelectedRemotely;
                arManager.OnArFocusChanged -= HandleArFocusChanged;
            }
        }
        
        void OnGUI()
        {
            // Simple on-screen debug info
            if (Application.isEditor)
            {
                GUILayout.BeginArea(new Rect(10, Screen.height - 150, 400, 140));
                GUILayout.Label("MapOS Event Demo", new GUIStyle(GUI.skin.label) { fontSize = 16 });
                
                if (GUILayout.Button("Send Test Focus"))
                    SendTestFocus();
                    
                if (GUILayout.Button("Send Test Selection"))
                    SendTestSelection();
                    
                if (GUILayout.Button("Clear Event Log"))
                    ClearEventLog();
                    
                GUILayout.EndArea();
            }
        }
    }
}