import { Component } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { provideRouter, Router, Routes } from '@angular/router';
import { AAD_MOUNT_ROOT_KEY, AadRouteService } from './aad-route.service';
import { AadRoutePipe } from '../pipes/aad-route.pipe';

@Component({ standalone: true, template: '' })
class DummyPageComponent {}

const mockAadRoutes: Routes = [
  {
    path: '',
    data: { [AAD_MOUNT_ROOT_KEY]: true },
    children: [
      { path: 'home', component: DummyPageComponent },
      { path: 'agents', component: DummyPageComponent },
      { path: 'agents/:id', component: DummyPageComponent },
      { path: 'skills', component: DummyPageComponent },
      { path: 'skills/:id', component: DummyPageComponent },
      { path: 'traits', component: DummyPageComponent },
      { path: 'tools', component: DummyPageComponent },
    ],
  },
];

describe('AadRouteService & AadRoutePipe (Spec 47)', () => {
  describe('standalone mode (root mount)', () => {
    let router: Router;
    let service: AadRouteService;
    let pipe: AadRoutePipe;

    beforeEach(async () => {
      TestBed.configureTestingModule({
        providers: [provideRouter(mockAadRoutes), AadRoutePipe],
      });
      router = TestBed.inject(Router);
      service = TestBed.inject(AadRouteService);
      pipe = TestBed.inject(AadRoutePipe);
      await router.navigateByUrl('/agents');
    });

    it('resolves empty mount prefix and preserves root-relative paths', () => {
      expect(service.getMountPrefix()).toBe('');
      expect(service.resolvePath('/agents')).toBe('/agents');
      expect(service.resolveCommands(['/agents', 'ag-1'])).toEqual(['/agents', 'ag-1']);
      expect(service.isAt('/agents')).toBeTrue();
      expect(service.isAt('/skills')).toBeFalse();
    });

    it('navigates directly to target path in standalone mode', async () => {
      await service.navigate(['/skills', 'sk-42']);
      expect(router.url).toBe('/skills/sk-42');
    });

    it('transforms string and array commands via AadRoutePipe', () => {
      expect(pipe.transform('/traits')).toBe('/traits');
      expect(pipe.transform(['/agents', 'ag-9'])).toEqual(['/agents', 'ag-9']);
    });
  });

  describe('embedded MFE-Shell mode (/home/aad mount)', () => {
    let router: Router;
    let service: AadRouteService;
    let pipe: AadRoutePipe;

    const shellHostRoutes: Routes = [
      {
        path: 'home',
        children: [
          {
            path: 'aad',
            children: mockAadRoutes,
          },
        ],
      },
    ];

    beforeEach(async () => {
      TestBed.configureTestingModule({
        providers: [provideRouter(shellHostRoutes), AadRoutePipe],
      });
      router = TestBed.inject(Router);
      service = TestBed.inject(AadRouteService);
      pipe = TestBed.inject(AadRoutePipe);
      await router.navigateByUrl('/home/aad/agents');
    });

    it('detects /home/aad mount prefix and prefixes all AAD routes', () => {
      expect(service.getMountPrefix()).toBe('/home/aad');
      expect(service.resolvePath('/agents')).toBe('/home/aad/agents');
      expect(service.resolvePath('/skills/new')).toBe('/home/aad/skills/new');
      expect(service.resolveCommands(['/agents', 'ag-1'])).toEqual(['/home/aad/agents', 'ag-1']);
      expect(service.isAt('/agents')).toBeTrue();
      expect(service.isAt('/skills')).toBeFalse();
    });

    it('does not double-prefix already-prefixed paths', () => {
      expect(service.resolvePath('/home/aad/agents')).toBe('/home/aad/agents');
    });

    it('handles /home/aad/home without prefix ambiguity', async () => {
      await router.navigateByUrl('/home/aad/home');
      expect(service.getMountPrefix()).toBe('/home/aad');
      expect(service.resolvePath('/skills')).toBe('/home/aad/skills');
      expect(service.isAt('/home')).toBeTrue();
    });

    it('keeps programmatic navigation inside /home/aad', async () => {
      await service.navigate(['/skills', 'sk-99']);
      expect(router.url).toBe('/home/aad/skills/sk-99');
      expect(service.getMountPrefix()).toBe('/home/aad');
    });

    it('transforms string and array commands via AadRoutePipe with /home/aad prefix', () => {
      expect(pipe.transform('/tools')).toBe('/home/aad/tools');
      expect(pipe.transform(['/skills', 'sk-7'])).toEqual(['/home/aad/skills', 'sk-7']);
    });
  });
});
