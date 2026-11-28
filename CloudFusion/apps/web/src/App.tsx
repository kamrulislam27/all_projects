import { Routes, Route } from 'react-router-dom';
import Dashboard from './pages/Dashboard';
import Login from './pages/Login';
import Register from './pages/Register';
import MyFiles from './pages/MyFiles';
import CloudAccounts from './pages/CloudAccounts';
import Transfers from './pages/Transfers';
import Synchronization from './pages/Synchronization';
import Backups from './pages/Backups';
import StorageAnalytics from './pages/StorageAnalytics';
import Devices from './pages/Devices';
import Organizations from './pages/Organizations';
import Notifications from './pages/Notifications';
import Settings from './pages/Settings';
import Subscription from './pages/Subscription';
import Navbar from './components/Navbar';
import Layout from './components/Layout';

function App() {
  return (
    <Layout>
      <Navbar />
      <Routes>
        <Route path="/" element={<Dashboard />} />
        <Route path="/login" element={<Login />} />
        <Route path="/register" element={<Register />} />
        <Route path="/files" element={<MyFiles />} />
        <Route path="/accounts" element={<CloudAccounts />} />
        <Route path="/transfers" element={<Transfers />} />
        <Route path="/sync" element={<Synchronization />} />
        <Route path="/backups" element={<Backups />} />
        <Route path="/analytics" element={<StorageAnalytics />} />
        <Route path="/devices" element={<Devices />} />
        <Route path="/organizations" element={<Organizations />} />
        <Route path="/notifications" element={<Notifications />} />
        <Route path="/settings" element={<Settings />} />
        <Route path="/subscription" element={<Subscription />} />
      </Routes>
    </Layout>
  );
}

export default App;
