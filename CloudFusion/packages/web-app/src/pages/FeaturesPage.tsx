import React from "react";

export function FeaturesPage() {
  return (
    <div style={{ padding: '24px', maxWidth: '1200px', margin: '0 auto' }}>
      <div style={{ marginBottom: '32px' }}>
        <h1 style={{ fontSize: '32px', fontWeight: 'bold', color: '#635BFF', marginBottom: '8px' }}>System Features</h1>
        <p style={{ fontSize: '16px', color: '#94A3B8' }}>Manage and configure CloudFusion capabilities</p>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(250px, 1fr))', gap: '24px', marginBottom: '32px' }}>
        {[
          { label: 'Total Features', value: '8' },
          { label: 'Active', value: '5' },
          { label: 'Pending', value: '2' },
          { label: 'Disabled', value: '1' }
        ].map((stat, i) => (
          <div key={i} style={{ padding: '24px', backgroundColor: '#111521', borderRadius: '12px', border: '1px solid #252C3D' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '16px' }}>
              <div style={{ width: '24px', height: '24px', backgroundColor: '#635BFF', borderRadius: '8px' }} />
              <div style={{ width: '8px', height: '8px', backgroundColor: '#10B981', borderRadius: '50%', animation: 'pulse 2s infinite' }} />
            </div>
            <p style={{ fontSize: '32px', fontWeight: 'bold', color: '#F8FAFC' }}>{stat.value}</p>
            <p style={{ fontSize: '14px', color: '#94A3B8', margin: 0 }}>{stat.label}</p>
          </div>
        ))}
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(300px, 1fr))', gap: '24px' }}>
        {[
          { title: 'Cloud Transfer', desc: 'Enable cloud-to-cloud transfer operations', active: true },
          { title: 'Local to Cloud Sync', desc: 'Enable local machine to cloud sync', active: true },
          { title: 'WebDAV Mount', desc: 'Mount remote storage as local drive via WebDAV', active: false },
          { title: 'Real-time Sync', desc: 'Real-time file synchronization across devices', active: true }
        ].map((feature, i) => (
          <div key={i} style={{ padding: '24px', backgroundColor: '#171C2B', borderRadius: '12px', border: '1px solid #252C3D', transition: 'border-color 0.2s' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'start', marginBottom: '16px' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '16px' }}>
                <div style={{ width: '48px', height: '48px', background: 'linear-gradient(135deg, #635BFF, #3B82F6)', borderRadius: '12px', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
                  <div style={{ width: '24px', height: '24px', backgroundColor: '#fff', opacity: 0.9 }} />
                </div>
                <div>
                  <h3 style={{ fontSize: '18px', fontWeight: '600', color: '#F8FAFC', margin: 0 }}>{feature.title}</h3>
                  <p style={{ fontSize: '14px', color: '#94A3B8', margin: '4px 0 0' }}>{feature.desc}</p>
                </div>
              </div>
              {feature.active ? (
                <span style={{ padding: '4px 12px', backgroundColor: 'rgba(16, 185, 129, 0.1)', color: '#10B981', borderRadius: '20px', fontSize: '12px', fontWeight: '600' }}>Active</span>
              ) : (
                <span style={{ padding: '4px 12px', backgroundColor: 'rgba(100, 116, 139, 0.1)', color: '#64748B', borderRadius: '20px', fontSize: '12px', fontWeight: '600' }}>Disabled</span>
              )}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
