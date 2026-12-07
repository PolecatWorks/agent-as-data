import { Injectable, inject } from '@angular/core';
import { ActivatedRouteSnapshot, NavigationExtras, Router } from '@angular/router';

export const AAD_MOUNT_ROOT_KEY = 'aadMountRoot';

@Injectable({ providedIn: 'root' })
export class AadRouteService {
  private readonly router = inject(Router);

  /**
   * Returns the normalized mount prefix under which Agent-as-Data is hosted:
   * - `''` when running standalone at root (e.g. `/agents/123`)
   * - `'/home/aad'` when mounted inside Mfe-shell at `/home/aad/...`
   */
  getMountPrefix(): string {
    const root = this.router.routerState?.snapshot?.root;
    if (!root) {
      return '';
    }
    const prefixSegments = this.findMountPrefixSegments(root, []);
    if (!prefixSegments || prefixSegments.length === 0) {
      return '';
    }
    return '/' + prefixSegments.join('/');
  }

  /**
   * Resolves a root-relative AAD path (e.g. `'/agents'` or `'/skills/new'`)
   * against the active mount prefix.
   */
  resolvePath(path: string): string {
    const trimmed = path.trim();
    if (!trimmed) {
      return this.getMountPrefix() || '/';
    }
    if (!trimmed.startsWith('/')) {
      return trimmed;
    }
    const prefix = this.getMountPrefix();
    if (!prefix) {
      return trimmed;
    }
    if (trimmed === prefix || trimmed.startsWith(`${prefix}/`)) {
      return trimmed;
    }
    return trimmed === '/' ? prefix : `${prefix}${trimmed}`;
  }

  /**
   * Resolves Angular `routerLink` / `router.navigate` command inputs so
   * root-absolute AAD segments stay inside the active host mount prefix.
   */
  resolveCommands(commands: string | readonly unknown[]): any[] {
    if (typeof commands === 'string') {
      return [this.resolvePath(commands)];
    }
    if (commands.length === 0) {
      return [];
    }
    const [first, ...rest] = commands;
    if (typeof first === 'string' && first.startsWith('/')) {
      return [this.resolvePath(first), ...rest];
    }
    return [...commands];
  }

  /**
   * Prefix-aware wrapper around `Router.navigate(...)`.
   */
  navigate(
    commands: readonly unknown[],
    extras?: NavigationExtras
  ): Promise<boolean> {
    const resolved = this.resolveCommands(commands);
    return extras !== undefined
      ? this.router.navigate(resolved, extras)
      : this.router.navigate(resolved);
  }

  /**
   * Prefix-aware wrapper around `Router.navigateByUrl(...)`.
   */
  navigateByUrl(url: string, extras?: NavigationExtras): Promise<boolean> {
    const resolved = this.resolvePath(url);
    return extras !== undefined
      ? this.router.navigateByUrl(resolved, extras)
      : this.router.navigateByUrl(resolved);
  }

  /**
   * Checks whether the current router URL path (excluding query params & fragment)
   * matches the given AAD route path within the active mount prefix.
   */
  isAt(path: string): boolean {
    const currentPath = this.normalizePathname(this.router.url);
    const targetPath = this.normalizePathname(this.resolvePath(path));
    return currentPath === targetPath;
  }

  private normalizePathname(url: string): string {
    const withoutQuery = (url || '').split('?')[0].split('#')[0];
    const trimmed = withoutQuery.replace(/\/+$/, '');
    return trimmed || '/';
  }

  private findMountPrefixSegments(
    snapshot: ActivatedRouteSnapshot,
    accumulated: string[]
  ): string[] | null {
    const currentSegments = snapshot.url.map((s) => s.path).filter((p) => p.length > 0);
    const nextAccumulated = [...accumulated, ...currentSegments];

    if (snapshot.routeConfig?.data?.[AAD_MOUNT_ROOT_KEY] === true) {
      return nextAccumulated;
    }

    for (const child of snapshot.children) {
      const found = this.findMountPrefixSegments(child, nextAccumulated);
      if (found !== null) {
        return found;
      }
    }

    return null;
  }
}
