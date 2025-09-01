using UnityEngine;
using UnityEngine.UI;
using UnityEngine.XR.ARCore;
using Google.XR.ARCoreExtensions;
using MapOS.AR;

namespace MapOS.AR
{
    /// <summary>
    /// Debug UI overlay for MapOS AR development
    /// Shows connection status, localization info, and quick actions
    /// </summary>
    public class MapOSDebugUI : MonoBehaviour
    {
        [Header("UI References")]
        public Canvas debugCanvas;
        public Text statusText;
        public Text locationText;
        public Button reconnectButton;
        public Button testTileButton;
        public Button clearTilesButton;
        public Toggle debugToggle;
        
        [Header("Dependencies")]
        public MapOSArManager arManager;
        public AREarthManager earthManager;
        
        private bool showDebugUI = true;
        
        void Start()
        {
            // Set up UI event handlers
            if (reconnectButton != null)
                reconnectButton.onClick.AddListener(OnReconnectClicked);
                
            if (testTileButton != null)
                testTileButton.onClick.AddListener(OnTestTileClicked);
                
            if (clearTilesButton != null)
                clearTilesButton.onClick.AddListener(OnClearTilesClicked);
                
            if (debugToggle != null)
            {
                debugToggle.isOn = showDebugUI;
                debugToggle.onValueChanged.AddListener(OnDebugToggleChanged);
            }
            
            // Find dependencies if not assigned
            if (arManager == null)
                arManager = FindObjectOfType<MapOSArManager>();
                
            if (earthManager == null)
                earthManager = FindObjectOfType<AREarthManager>();
        }
        
        void Update()
        {
            UpdateStatusUI();
            
            // Toggle debug UI with volume buttons or keyboard
            if (Input.GetKeyDown(KeyCode.F1) || Input.GetKeyDown(KeyCode.VolumeUp))
            {
                ToggleDebugUI();
            }
        }
        
        void UpdateStatusUI()
        {
            if (!showDebugUI) return;
            
            // Connection and localization status
            if (statusText != null)
            {
                string status = GetConnectionStatus() + "\n" + GetLocalizationStatus();
                statusText.text = status;
            }
            
            // GPS location info
            if (locationText != null && earthManager != null)
            {
                var pose = earthManager.cameraGeospatialPose;
                string location = $"GPS: {pose.latitude:F6}, {pose.longitude:F6}\n" +
                                 $"Alt: {pose.altitude:F1}m\n" +
                                 $"Heading: {pose.heading:F1}°\n" +
                                 $"H.Acc: {pose.horizontalAccuracy:F1}m\n" +
                                 $"H.Acc: {pose.headingAccuracy:F1}°";
                locationText.text = location;
            }
        }
        
        string GetConnectionStatus()
        {
            if (arManager == null) return "AR Manager: Missing";
            
            // This would need to be exposed from MapOSArManager
            // For now, return basic status
            return "MapOS: Connected"; // Placeholder
        }
        
        string GetLocalizationStatus()
        {
            if (earthManager == null) return "Earth Manager: Missing";
            
            var earthState = earthManager.earthTrackingState;
            var pose = earthManager.cameraGeospatialPose;
            
            string status = $"Earth: {earthState}";
            
            switch (earthState)
            {
                case UnityEngine.XR.ARFoundation.TrackingState.None:
                    status += " (Initializing...)";
                    break;
                case UnityEngine.XR.ARFoundation.TrackingState.Limited:
                    status += " (Limited - move camera)";
                    break;
                case UnityEngine.XR.ARFoundation.TrackingState.Tracking:
                    status += " ✓ (Ready)";
                    break;
            }
            
            return status;
        }
        
        void ToggleDebugUI()
        {
            showDebugUI = !showDebugUI;
            
            if (debugCanvas != null)
            {
                debugCanvas.gameObject.SetActive(showDebugUI);
            }
            
            if (debugToggle != null)
            {
                debugToggle.isOn = showDebugUI;
            }
        }
        
        // UI Event Handlers
        void OnReconnectClicked()
        {
            Debug.Log("[MapOS Debug] Manual reconnect requested");
            // This would trigger reconnection in MapOSArManager
            // Implementation depends on exposing reconnect method
        }
        
        void OnTestTileClicked()
        {
            Debug.Log("[MapOS Debug] Creating test tile");
            
            if (arManager != null)
            {
                // Create a test tile in front of camera
                var camera = Camera.main;
                Vector3 testPos = camera.transform.position + camera.transform.forward * 2f;
                
                // Convert to ENU (simplified)
                Vector3 enuPos = new Vector3(testPos.x, testPos.z, testPos.y);
                
                // This would need to be a public method on MapOSArManager
                // arManager.CreateProgramTile(enuPos, "test.exe");
            }
        }
        
        void OnClearTilesClicked()
        {
            Debug.Log("[MapOS Debug] Clearing all tiles");
            
            // Find and destroy all tile objects
            GameObject[] tiles = GameObject.FindGameObjectsWithTag("MapOSTile");
            foreach (var tile in tiles)
            {
                DestroyImmediate(tile);
            }
            
            // Also clear from dictionary (would need public method)
            // arManager.ClearAllTiles();
        }
        
        void OnDebugToggleChanged(bool isOn)
        {
            showDebugUI = isOn;
            if (debugCanvas != null)
            {
                debugCanvas.gameObject.SetActive(showDebugUI);
            }
        }
        
        // Helper methods for development
        public void LogMessage(string message)
        {
            if (showDebugUI)
            {
                Debug.Log($"[MapOS Debug] {message}");
            }
        }
        
        public void ShowToast(string message, float duration = 2f)
        {
            if (showDebugUI)
            {
                // Could implement toast notification here
                Debug.Log($"[MapOS Toast] {message}");
            }
        }
        
        void OnGUI()
        {
            if (!showDebugUI || Application.isEditor) return;
            
            // Simple on-screen debug info for device testing
            GUILayout.BeginArea(new Rect(10, 10, 300, 200));
            GUILayout.Label($"MapOS AR Debug", new GUIStyle(GUI.skin.label) { fontSize = 16 });
            GUILayout.Label($"FPS: {1f / Time.deltaTime:F0}");
            
            if (earthManager != null)
            {
                var state = earthManager.earthTrackingState;
                var color = state == UnityEngine.XR.ARFoundation.TrackingState.Tracking ? 
                    Color.green : Color.yellow;
                
                var oldColor = GUI.color;
                GUI.color = color;
                GUILayout.Label($"Earth: {state}");
                GUI.color = oldColor;
            }
            
            GUILayout.EndArea();
        }
    }
}