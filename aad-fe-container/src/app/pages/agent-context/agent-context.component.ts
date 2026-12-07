import { Component, inject } from '@angular/core';
import { TopNavbarComponent } from '../../components/shared/top-navbar/top-navbar.component';
import { AadRouteService } from '../../services/aad-route.service';

import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatIconModule } from '@angular/material/icon';
import { MatInputModule } from '@angular/material/input';
import { MatSliderModule } from '@angular/material/slider';
import { MatCardModule } from '@angular/material/card';
import { MatChipsModule } from '@angular/material/chips';
import { MatMenuModule } from '@angular/material/menu';
import { RouterModule, Router } from '@angular/router';
import { ApiService } from '../../services/api.service';
import { APP_NAV_MENU_ITEMS } from '../../models/navigation';
import {
  ConceptGuideComponent,
  ConceptTabMapping,
} from '../../components/concept-guide/concept-guide.component';

@Component({
  selector: 'app-agent-context',
  standalone: true,
  imports: [
    TopNavbarComponent,
    CommonModule,
    FormsModule,
    RouterModule,
    MatButtonModule,
    MatFormFieldModule,
    MatIconModule,
    MatInputModule,
    MatSliderModule,
    MatCardModule,
    MatChipsModule,
    MatMenuModule,
    ConceptGuideComponent,
  ],
  templateUrl: './agent-context.component.html',
  styleUrls: ['./agent-context.component.scss'],
})
export class AgentContextComponent {
  menuItems = APP_NAV_MENU_ITEMS;

  readonly conceptGuideMappings: ConceptTabMapping[] = [
    {
      icon: 'search',
      iconColor: 'text-indigo-600',
      title: '1. Natural Language Task Context',
      description:
        'Searches vector embeddings and keyword indexes to discover relevant agent entities based on high-level task goals.',
    },
    {
      icon: 'tune',
      iconColor: 'text-emerald-600',
      title: '2. AST Trace Depth',
      description:
        'Configures structural subgraph traversal depth across agent skills, traits, and prompt boundaries.',
    },
    {
      icon: 'psychology',
      iconColor: 'text-blue-600',
      title: '3. Top Semantic Matches',
      description:
        'Ranks and previews matched agent components with entity type indicators and relevance scoring.',
    },
  ];

  searchQuery: string = '';
  traceDepth: number = 5;
  searchResults: any[] = [];
  isSearching: boolean = false;

  private readonly aadRoute = inject(AadRouteService);

  constructor(
    private apiService: ApiService,
    private router: Router,
  ) {}

  onKeydown(event: KeyboardEvent): void {
    if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      this.onSearch();
    }
  }

  onSearch(): void {
    const trimmed = this.searchQuery.trim();
    if (!trimmed) return;
    this.searchQuery = trimmed;
    this.isSearching = true;
    this.apiService.searchAgentContext(trimmed, this.traceDepth).subscribe({
      next: (results) => {
        this.searchResults = results;
        this.isSearching = false;
      },
      error: (err) => {
        console.error('Error searching context:', err);
        this.isSearching = false;
      },
    });
  }

  viewDetails(result: any): void {
    if (!result || !result.entity_id) return;
    const type = (result.entity_type || '').toLowerCase();
    if (type.includes('agent')) {
      this.aadRoute.navigate(['/agents', result.entity_id]);
    } else if (type.includes('skill')) {
      this.aadRoute.navigate(['/skills', result.entity_id]);
    } else if (type.includes('trait')) {
      this.aadRoute.navigate(['/traits', result.entity_id]);
    } else if (type.includes('tool')) {
      this.aadRoute.navigate(['/tools', result.entity_id]);
    } else {
      this.aadRoute.navigate(['/detail'], {
        queryParams: { id: result.entity_id, type: result.entity_type },
      });
    }
  }
}
