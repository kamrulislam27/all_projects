export default function Subscription() {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-900">Subscription</h1>
        <p className="text-gray-600 mt-1">Manage your CloudFusion subscription plan.</p>
      </div>

      <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
        <h3 className="text-lg font-semibold text-gray-900 mb-4">Current Plan</h3>
        <p className="text-gray-600">Free tier — Personal use</p>
        <p className="text-xs text-gray-500 mt-2">CloudFusion subscriptions are separate from your cloud storage provider subscriptions.</p>
      </div>
    </div>
  );
}
