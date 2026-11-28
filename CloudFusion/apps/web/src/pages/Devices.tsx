export default function Devices() {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-900">Devices</h1>
        <p className="text-gray-600 mt-1">Manage your registered desktop devices.</p>
      </div>

      <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
        <div className="text-center py-8 text-gray-500">
          No devices registered. Install the CloudFusion desktop app and register your device.
        </div>
      </div>
    </div>
  );
}
