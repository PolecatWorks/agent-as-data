import { Pipe, PipeTransform, inject } from '@angular/core';
import { AadRouteService } from '../services/aad-route.service';

@Pipe({
  name: 'aadRoute',
  standalone: true,
  pure: false,
})
export class AadRoutePipe implements PipeTransform {
  private readonly aadRoute = inject(AadRouteService);

  transform(value: string | readonly unknown[] | null | undefined): any[] | string {
    if (value == null) {
      return '';
    }
    if (typeof value === 'string') {
      return this.aadRoute.resolvePath(value);
    }
    return this.aadRoute.resolveCommands(value);
  }
}
