import { Component } from '@angular/core';
import { AadRouteService } from '../../../services/aad-route.service';
import { EmptyStateComponent } from '../../../components/shared/empty-state/empty-state.component';

@Component({
  selector: 'app-skill-empty',
  standalone: true,
  imports: [EmptyStateComponent],
  templateUrl: './skill-empty.component.html'
})
export class SkillEmptyComponent {
  constructor(private aadRoute: AadRouteService) {}

  onCreateNew(): void {
    this.aadRoute.navigate(['/skills/new']);
  }
}
