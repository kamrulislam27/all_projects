export default function Organizations() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Organizations</h1>
          <p className="text-gray-600 mt-1">Manage your organization workspaces and members.</p>
        </div>
        <button className="px-4 py-2 bg-blue-600 text-white rounded-md font-medium hover:bg-blue-700 transition-colors">Create Organization</button>
      </div>

      <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
        <div className="text-center py-8 text-gray-500">
          No organizations. Create your first organization to collaborate with a team.
        </div>
      </div>
    </div>
  );
}
